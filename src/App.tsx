import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { ChangeSet, type Text } from '@codemirror/state'
import { isolateHistory } from '@codemirror/commands'
import { EditorView, type ViewUpdate } from '@codemirror/view'
import { openSearchPanel } from '@codemirror/search'
import * as Tooltip from '@radix-ui/react-tooltip'
import { Group, Panel, Separator } from 'react-resizable-panels'
import {
  ArrowLeft,
  ArrowRight,
  ChevronDown,
  CircleArrowUp,
  Clock3,
  CodeXml,
  Ellipsis,
  FolderOpen,
  Maximize,
  Minimize,
  Monitor,
  Moon,
  PanelLeft,
  PanelRight,
  Plus,
  Search,
  SearchCode,
  Settings,
  Star,
  Sun,
  Zap,
} from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { watch } from '@tauri-apps/plugin-fs'
import { nameOf, type Heading } from './document'
import AnalysisWorker from './analysis.worker?worker'
import { analysisInput } from './analysis'
import { Editor, jump, jumpToMatch, captureSession, type SearchTarget } from './editor/Editor'
import {
  choose,
  blank,
  desktop,
  harmony,
  loadFile,
  listFolder,
  mac,
  mod,
  imageSource,
  writeFile,
  type Entry,
  type FileData,
  isLocal,
} from './files'
import { IconButton, Menu, Modal, type Action } from './ui/Controls'
import { useUpdates } from './ui/Updates'
import { Files, Finder, flatten, type FinderMode } from './ui/Files'
import { findSection, Outline, WorkspaceSearch } from './ui/Navigation'
import { getDraft, setDraft } from './draft'
import { anchorIds, relativeNote } from './editor/links'
import { markdownFile } from './files'
import { fileActions, FileAction, type Operation } from './ui/FileAction'
import { ContextMenu } from './ui/Context'

function loadList(key: string): string[] {
  const ids: string[] = JSON.parse(localStorage.getItem(key) ?? '[]')
  return ids.filter((id) => !id.startsWith('guide:'))
}
function saveList(key: string, ids: string[]) {
  // External documents can be reopened only while the picker grant is alive.
  localStorage.setItem(key, JSON.stringify(harmony ? [] : ids))
}
const themes = [
  { id: 'light', name: '浅色', icon: Sun },
  { id: 'dark', name: '深色', icon: Moon },
  { id: 'system', name: '跟随系统', icon: Monitor },
] as const
type Theme = (typeof themes)[number]['id']
const defaultPrefs = { size: 15, width: 760, leading: 1.75, theme: 'system' as Theme, saveImages: true }
const initial = blank()
type Prompt = { title: string; message: string; actions: Action[] }
type EditBatch = { before: Text; changes: ChangeSet }
const under = (id: string, path: string) =>
  id === path || id.startsWith(path + '/') || id.startsWith(path + '\\')

export default function App() {
  const view = useRef<EditorView | null>(null)
  const [file, setFile] = useState(initial)
  const [session, setSession] = useState(0)
  const [dirty, setDirty] = useState(false)
  const updates = useUpdates(dirty)
  const [source, setSource] = useState(false)
  const [folder, setFolder] = useState('')
  const [entries, setEntries] = useState<Entry[]>([])
  const [stats, setStats] = useState<{ headings: Heading[]; chars: number } | null>(null)
  const offset = useRef(0)
  const [section, setSection] = useState(0)
  const cache = useRef(new Map<string, { file: FileData; editor: ReturnType<typeof captureSession> }>())
  const restoreEditor = useRef<ReturnType<typeof captureSession> | undefined>(undefined)
  const searchTarget = useRef<SearchTarget | undefined>(undefined)
  const worker = useRef<Worker | null>(null)
  const revision = useRef(0)
  const analysisTimer = useRef(0)
  const pending = useRef<EditBatch | null>(null)
  const draftBatch = useRef<EditBatch | null>(null)
  const pasted = useRef(new Map<string, File>())
  const [sidebar, setSidebar] = useState(innerWidth >= 850)
  const [outline, setOutline] = useState(true)
  const [floating, setFloating] = useState(false)
  const canvas = useRef<HTMLElement>(null)
  const [narrow, setNarrow] = useState(false)
  const [searching, setSearching] = useState(false)
  const [focus, setFocus] = useState(false)
  const [finder, setFinder] = useState<FinderMode | null>(null)
  const [dialog, setDialog] = useState<'settings' | 'updates' | null>(null)
  const [prefs, setPrefs] = useState<typeof defaultPrefs>(() => ({
    ...defaultPrefs,
    ...JSON.parse(localStorage.getItem('prefs') ?? '{}'),
  }))
  const themeIndex = themes.findIndex((theme) => theme.id === prefs.theme)
  const ThemeIcon = themes[themeIndex].icon
  const [recent, setRecent] = useState(() => loadList('recent'))
  const [stars, setStars] = useState(() => loadList('stars'))
  const [prompt, setPrompt] = useState<Prompt | null>(null)
  const [operation, setOperation] = useState<Operation | null>(null)
  const pendingAnchor = useRef('')
  const jumpHistory = useRef(new Map<number, number>())
  const [treeVersion, setTreeVersion] = useState(0)
  const [notice, setNotice] = useState('')
  const [history, setHistory] = useState({ ids: [initial.id], index: 0 })
  const timer = useRef(0)
  const draftTimer = useRef(0)
  const saved = useRef<Text | null>(null)
  const recovered = useRef(false)
  const active = useRef(file)
  active.current = file

  useLayoutEffect(() => {
    if (desktop)
      getCurrentWindow()
        .setTheme(prefs.theme === 'system' ? null : prefs.theme)
        .catch(report)
    const system = window.matchMedia('(prefers-color-scheme: dark)')
    const apply = () => {
      document.documentElement.dataset.theme =
        prefs.theme === 'system' ? (system.matches ? 'dark' : 'light') : prefs.theme
    }
    apply()
    if (prefs.theme !== 'system') return
    system.addEventListener('change', apply)
    return () => system.removeEventListener('change', apply)
  }, [prefs.theme])

  useEffect(() => {
    const observer = new ResizeObserver(([entry]) => setNarrow(entry.contentRect.width <= 900))
    observer.observe(canvas.current!)
    return () => observer.disconnect()
  }, [])

  useLayoutEffect(() => {
    const analyzer = new AnalysisWorker()
    worker.current = analyzer
    analyzer.onmessage = ({ data }) => {
      if (data.revision !== revision.current) return
      setStats({ chars: data.chars, headings: data.headings })
    }
    analyzer.postMessage({ revision: revision.current, text: initial.text })
    return () => {
      clearTimeout(analysisTimer.current)
      clearTimeout(draftTimer.current)
      analyzer.terminate()
    }
  }, [])

  function notify(text: string) {
    clearTimeout(timer.current)
    setNotice(text)
    timer.current = window.setTimeout(() => setNotice(''), 3300)
  }
  function report(e: unknown) {
    notify(e instanceof Error ? e.message : String(e))
  }
  function remember(id: string) {
    if (id.startsWith('new:')) return
    setRecent((previous) => [id, ...previous.filter((v) => v !== id)].slice(0, 30))
  }
  function toggleStar(id: string) {
    setStars((items) => (items.includes(id) ? items.filter((i) => i !== id) : [id, ...items]))
  }
  function load(doc: FileData, index?: number, restore = false, target?: SearchTarget) {
    clearTimeout(draftTimer.current)
    clearTimeout(analysisTimer.current)
    pending.current = null
    draftBatch.current = null
    pasted.current.clear()
    const old = active.current
    const editor = view.current
    if (
      editor &&
      old.id !== doc.id &&
      !old.id.startsWith('new:') &&
      !recovered.current &&
      saved.current?.eq(editor.state.doc)
    ) {
      cache.current.set(old.id, { file: old, editor: captureSession(editor) })
    }
    const last = cache.current.get(doc.id)
    cache.current.delete(doc.id)
    if (cache.current.size > 5) cache.current.delete(cache.current.keys().next().value!)
    restoreEditor.current = !restore && last && last.file.text === doc.text ? last.editor : undefined
    searchTarget.current = target
    setFloating(false)
    saved.current = null
    recovered.current = restore
    setSession((n) => n + 1)
    setFile(doc)
    setDirty(restore)
    setStats(null)
    worker.current!.postMessage({ revision: ++revision.current, text: doc.text })
    offset.current = 0
    setSection(0)
    remember(doc.id)
    setHistory((prev) => {
      if (index !== undefined) return { ...prev, index }
      if (doc.id === prev.ids[prev.index]) return prev
      const ids = prev.ids.slice(0, prev.index + 1).filter((id) => !id.startsWith('new:'))
      return { ids: [...ids, doc.id], index: ids.length }
    })
    if (innerWidth < 850) setSidebar(false)
  }
  function onEdit({ state, startState, changes }: ViewUpdate) {
    const doc = state.doc
    const changed = recovered.current || !saved.current?.eq(doc)
    setDirty(changed)
    const id = ++revision.current
    clearTimeout(analysisTimer.current)
    clearTimeout(draftTimer.current)
    if (pending.current) pending.current.changes = pending.current.changes.compose(changes)
    else pending.current = { before: startState.doc, changes }
    analysisTimer.current = window.setTimeout(() => {
      const batch = pending.current!
      pending.current = null
      if (draftBatch.current)
        draftBatch.current.changes = draftBatch.current.changes.compose(batch.changes)
      else draftBatch.current = batch
      worker.current!.postMessage({ revision: id, ...analysisInput(batch.before, doc, batch.changes) })
    }, 100)
    draftTimer.current = window.setTimeout(() => {
      const batch = draftBatch.current!
      draftBatch.current = null
      setDraft(changed ? { ...batch, file: active.current, doc } : null).catch(report)
    }, 700)
  }
  function discard() {
    clearTimeout(draftTimer.current)
    draftBatch.current = null
    setDraft(null).catch(report)
  }
  async function save(as = false): Promise<boolean> {
    const doc = view.current!.state.doc
    if (!as && !dirty && (isLocal(file.id) || file.id.startsWith('harmony:'))) {
      notify('已保存')
      return true
    }
    try {
      const write = await writeFile(
        file,
        doc.toString(),
        as,
        folder,
        prefs.saveImages ? pasted.current : undefined,
      )
      if (!write) return false
      const { result, images } = write
      const editor = view.current!
      if (images.length) {
        const changes = ChangeSet.of(images, doc.length)
        if (editor.state.doc === doc) {
          editor.dispatch({ changes, annotations: isolateHistory.of('full') })
          saved.current = editor.state.doc
        } else saved.current = changes.apply(doc)
      } else saved.current = doc
      pasted.current.clear()
      recovered.current = false
      active.current = result
      setFile(result)
      remember(result.id)
      setHistory((prev) => ({
        ...prev,
        ids: prev.ids.map((v, i) => (i === prev.index ? result.id : v)),
      }))
      const changed = !editor.state.doc.eq(saved.current)
      setDirty(changed)
      if (!changed) discard()
      if (folder && result.id !== file.id) refreshFolder()
      notify(desktop || harmony ? '已保存' : '已下载 Markdown 文件')
      return !changed
    } catch (e) {
      if (e === 'EXTERNAL_CHANGE') conflict()
      else report(e)
      return false
    }
  }
  function confirmLeave(run: () => void) {
    if (!dirty) {
      run()
      return
    }
    setPrompt({
      title: '保存更改？',
      message: '“' + nameOf(file.id) + '” 还有未保存的内容。',
      actions: [
        {
          name: '放弃更改',
          run: () => {
            discard()
            run()
          },
        },
        {
          name: '保存',
          run: async () => {
            if (await save()) run()
          },
        },
      ],
    })
  }
  function conflict() {
    setPrompt({
      title: '文件已在外部修改',
      message: '磁盘上的版本已改变。重新加载会放弃当前编辑，也可以将当前内容另存为副本。',
      actions: [
        {
          name: '重新加载',
          run: () =>
            loadFile(file.id)
              .then((doc) => {
                discard()
                load(doc)
              })
              .catch(report),
        },
        { name: '另存为', run: () => save(true) },
      ],
    })
  }
  function goToAnchor(fragment: string, headings: Heading[]) {
    const id = fragment.toLowerCase()
    const ids = anchorIds(headings)
    const index = ids.indexOf(id)
    const heading = index < 0 ? headings.find((h) => h.title.toLowerCase() === id) : headings[index]
    if (!heading) {
      notify('未找到标题 “' + fragment + '”')
      return
    }
    jump(view.current!, heading)
    return true
  }
  useEffect(() => {
    if (!stats || !pendingAnchor.current) return
    goToAnchor(pendingAnchor.current, stats.headings)
    pendingAnchor.current = ''
  }, [stats])
  async function follow(link: string) {
    if (/^https?:\/\//i.test(link)) {
      if (desktop) await invoke('open_url', { url: link })
      else window.open(link, '_blank', 'noopener,noreferrer')
      return
    }
    const [raw, hash = ''] = link.split('#')
    const fragment = decodeURIComponent(hash)
    const path = decodeURIComponent(raw)
    if (path && (!markdownFile.test(path) || /^([/\\]|\w+:)/.test(path)))
      throw Error('仅支持网址、相对 Markdown 路径和标题链接')
    const id = path ? relativeNote(file.id, path) : file.id
    if (id === file.id) {
      if (!fragment) return
      const headings = stats?.headings ?? []
      jumpHistory.current.set(history.index, view.current!.state.selection.main.head)
      if (!goToAnchor(fragment, headings)) return
      setHistory({ ids: [...history.ids.slice(0, history.index + 1), id], index: history.index + 1 })
      return
    }
    openId(id, undefined, undefined, fragment)
  }
  function openId(id: string, index?: number, target?: SearchTarget, fragment = '') {
    setFinder(null)
    if (id === file.id && index !== undefined) {
      const editor = view.current!
      jumpHistory.current.set(history.index, editor.state.selection.main.head)
      const anchor = Math.min(editor.state.doc.length, jumpHistory.current.get(index) ?? 0)
      editor.dispatch({ selection: { anchor }, scrollIntoView: true })
      editor.focus()
      setHistory({ ...history, index })
      return
    }
    if (target && id === file.id) jumpToMatch(view.current!, target)
    if (!id || id === file.id) return
    confirmLeave(() =>
      loadFile(id, cache.current.get(id)?.file)
        .then((doc) => {
          pendingAnchor.current = fragment
          load(doc, index, false, target)
        })
        .catch(report),
    )
  }
  function refreshFolder() {
    setTreeVersion((n) => n + 1)
    listFolder(folder).then(setEntries).catch(report)
  }
  async function editEntry({ action, path }: Operation, name: string) {
    const destination = action === 'move' ? await choose(true) : null
    if (action === 'move' && !destination) return
    const result = await invoke<string | null>('workspace_edit', {
      root: folder,
      action,
      path,
      name,
      destination,
    })
    setOperation(null)
    refreshFolder()
    if (action === 'newFolder') return
    if (action === 'newFile') {
      if (result) openId(result)
      return
    }
    const remap = (id: string) => (under(id, path) ? (result ? result + id.slice(path.length) : '') : id)
    setRecent((items) => items.map(remap).filter(Boolean))
    setStars((items) => items.map(remap).filter(Boolean))
    for (const key of cache.current.keys()) if (under(key, path)) cache.current.delete(key)
    const next = remap(file.id)
    const current = next ? { ...file, id: next } : blank()
    setHistory((prev) => {
      const before = prev.ids.slice(0, prev.index).map(remap).filter(Boolean)
      return {
        ids: [
          ...before,
          current.id,
          ...prev.ids
            .slice(prev.index + 1)
            .map(remap)
            .filter(Boolean),
        ],
        index: before.length,
      }
    })
    if (!next) {
      saved.current = null
      load(current, history.ids.slice(0, history.index).map(remap).filter(Boolean).length)
    } else if (next !== file.id) setFile(current)
  }
  function manage(op: Operation) {
    function start() {
      if (op.action === 'move') void editEntry(op, '').catch(report)
      else setOperation(op)
    }
    if (dirty && under(file.id, op.path) && !op.action.startsWith('new')) {
      setPrompt({
        title: '保存更改？',
        message: '请先保存当前文档再操作文件。',
        actions: [
          {
            name: '保存',
            run: async () => {
              if (await save()) start()
            },
          },
        ],
      })
    } else start()
  }
  async function changeFolder(path: string) {
    const items = await listFolder(path)
    setEntries(items)
    setFolder(path)
    setSidebar(true)
    const first = items.find((i) => !i.children)?.id
    const doc = first ? await loadFile(first) : blank()
    load(doc)
  }
  function choosePath(directory = false) {
    confirmLeave(() =>
      choose(directory)
        .then(async (path) => {
          if (!path) return
          if (directory) await changeFolder(path)
          else load(await loadFile(path))
        })
        .catch(report),
    )
  }
  function output(mode: 'html' | 'pdf' | 'print') {
    const doc = view.current!.state.doc
    void import('./output')
      .then(({ exportDocument }) => exportDocument(file.id, doc.toString(), mode))
      .catch(report)
  }
  function find() {
    openSearchPanel(view.current!)
  }
  function newFile() {
    confirmLeave(() => load(blank()))
  }
  function checkUpdates() {
    setDialog('updates')
    void updates?.checkNow()
  }
  async function insertImage(blob: File) {
    const editor = view.current!
    const path = await imageSource(file.id, blob)
    if (view.current !== editor) return
    if (desktop && !isLocal(file.id)) pasted.current.set(path, blob)
    const alt = blob.name.replace(/[\[\]\\\r\n]/g, '') || '图片'
    editor.dispatch({
      ...editor.state.replaceSelection('![' + alt + '](' + path + ')'),
      userEvent: 'input.paste',
      annotations: isolateHistory.of('full'),
      scrollIntoView: true,
    })
  }

  useEffect(() => {
    saved.current = view.current!.state.doc
  }, [session])
  useEffect(() => {
    localStorage.setItem('prefs', JSON.stringify(prefs))
  }, [prefs])
  useEffect(() => {
    saveList('stars', stars)
  }, [stars])
  useEffect(() => {
    saveList('recent', recent)
  }, [recent])
  useEffect(() => {
    const title = (dirty ? '• ' : '') + nameOf(file.id) + ' — HelloMark'
    document.title = title
    if (desktop) getCurrentWindow().setTitle(title).catch(report)
  }, [file.id, dirty])

  const events = useRef({
    close: () => {},
    open: (_id: string) => {},
    changed: () => {},
    menu: (_id: string) => {},
  })
  events.current = {
    close: () => {
      if (!updates?.installing) confirmLeave(() => getCurrentWindow().destroy())
    },
    open: openId,
    menu: (id) => {
      if (prompt || dialog || finder || searching) return
      if (id === 'update') checkUpdates()
      if (id === 'new') newFile()
      if (id === 'open' || id === 'folder') choosePath(id === 'folder')
      if (id === 'save' || id === 'save-as') void save(id === 'save-as')
    },
    changed: () => {
      if (!isLocal(file.id) || prompt) return
      loadFile(file.id, file)
        .then((next) => {
          if (next !== file && file === active.current) {
            if (recovered.current || !saved.current?.eq(view.current!.state.doc)) conflict()
            else {
              load(next)
              notify('已载入外部更改')
            }
          }
        })
        .catch(report)
    },
  }
  useEffect(() => {
    async function launch() {
      const draft = await getDraft()
      const id = desktop ? await invoke<string | null>('take_open_file') : null
      if (draft) {
        if (draft.id.startsWith('guide:')) draft.id = initial.id
        load(draft, undefined, true)
        notify('已恢复未保存的草稿')
        if (id) remember(id)
      } else if (id) openId(id)
    }
    launch().catch(report)
    if (!desktop) return
    const close = getCurrentWindow().onCloseRequested((e) => {
      e.preventDefault()
      events.current.close()
    })
    const open = listen('open-document', async () => {
      const id = await invoke<string | null>('take_open_file')
      if (id) events.current.open(id)
    })
    const menu = listen<string>('file-menu', (e) => events.current.menu(e.payload))
    return () => {
      close.then((fn) => fn())
      open.then((fn) => fn())
      menu.then((fn) => fn())
    }
  }, [])
  useEffect(() => {
    if (!isLocal(file.id)) return
    const check = () => events.current.changed()
    window.addEventListener('focus', check)
    const subscription = watch(file.id, check, { delayMs: 450 })
    subscription.catch(report)
    return () => {
      window.removeEventListener('focus', check)
      subscription.then((stop) => stop()).catch(report)
    }
  }, [file.id, file.revision])

  useLayoutEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (
        document.getElementById('print-preview') ||
        e.isComposing ||
        finder ||
        dialog ||
        prompt ||
        searching ||
        operation
      )
        return
      if (e.key === 'Escape' && floating) {
        setFloating(false)
        view.current?.focus()
        return
      }
      if (e.key === 'Escape' && focus) {
        setFocus(false)
        return
      }
      if (!(mac ? e.metaKey : e.ctrlKey) || e.altKey) return
      switch (e.key.toLowerCase()) {
        case 'p':
          if (harmony) return
          output('print')
          break
        case 's':
          void save(e.shiftKey)
          break
        case 'o':
          if (!harmony || !e.shiftKey) choosePath(e.shiftKey)
          break
        case 'n':
          newFile()
          break
        case 'k':
          if (e.shiftKey) setFloating(!floating)
          else setFinder('快速打开')
          break
        case 'f':
          if (e.shiftKey && folder) setSearching(true)
          else find()
          break
        case ',':
          setDialog('settings')
          break
        case 't':
          if (!e.shiftKey) return
          setPrefs({ ...prefs, theme: themes[(themeIndex + 1) % themes.length].id })
          break
        case '/':
          setSource(!source)
          break
        case 'l':
          if (!e.shiftKey) return
          setSidebar(!sidebar)
          break
        default:
          return
      }
      e.preventDefault()
      e.stopPropagation()
    }
    const unload = (event: BeforeUnloadEvent) => {
      if (dirty && !desktop) {
        event.preventDefault()
        event.returnValue = true
      }
    }
    window.addEventListener('beforeunload', unload)
    window.addEventListener('keydown', key, true)
    return () => {
      window.removeEventListener('keydown', key, true)
      window.removeEventListener('beforeunload', unload)
    }
  })

  const files: Action[] = [
    ...(desktop && folder
      ? fileActions({ id: folder, name: nameOf(folder), children: entries }, manage, true)
      : []),
    { name: '新建文档', shortcut: mod + 'N', run: newFile },
    { name: '打开文件…', shortcut: mod + 'O', run: () => choosePath() },
    ...(harmony ? [] : [{ name: '打开文件夹…', shortcut: mod + '⇧O', run: () => choosePath(true) }]),
  ]
  const more: (Action | null)[] = [
    ...files,
    null,
    { name: '保存', shortcut: mod + 'S', run: () => save() },
    { name: '另存为…', shortcut: mod + '⇧S', run: () => save(true) },
    ...(harmony
      ? []
      : [
          { name: '导出 PDF…', run: () => output('pdf') },
          { name: '导出 HTML…', run: () => output('html') },
          { name: '打印…', shortcut: mod + 'P', run: () => output('print') },
        ]),
    null,
    { name: '源码模式', checked: source, run: () => setSource(!source) },
    {
      name: '显示侧栏',
      checked: sidebar,
      run: () => {
        setFocus(false)
        setSidebar(!sidebar)
      },
    },
    {
      name: stars.includes(file.id) ? '取消收藏' : '添加收藏',
      run: () => (file.id.startsWith('new:') ? notify('请先保存文档') : toggleStar(file.id)),
    },
    ...(updates
      ? [{ name: updates.availableVersion ? '查看更新…' : '检查更新…', run: checkUpdates }]
      : []),
    { name: '设置', run: () => setDialog('settings') },
  ]
  const titles = useMemo(() => {
    const headings = stats?.headings ?? []
    const hasRoot =
      headings.length > 1 && headings[0].level === 1 && !headings.some((h, i) => i > 0 && h.level === 1)
    return hasRoot ? headings.slice(1) : headings
  }, [stats])
  function trackSection(at: number) {
    offset.current = at
    setSection(findSection(titles, at))
  }
  useEffect(() => trackSection(offset.current), [titles])
  const hasSidebar = sidebar && !focus
  const parent = file.id.split(/[/\\]/).at(-2)
  const showOutline = outline && !focus && !narrow && titles.length > 0
  const paths = !finder
    ? []
    : finder === '最近打开'
      ? recent
      : finder === '收藏'
        ? stars
        : [...new Set([...flatten(entries), ...recent])]
  const themeMenu = (
    <Menu
      label="切换主题"
      compact
      title={'切换主题 · ' + themes[themeIndex].name + (desktop || harmony ? '  ' + mod + '⇧T' : '')}
      items={themes.map(({ id, name }) => ({
        name,
        checked: prefs.theme === id,
        run: () => {
          setPrefs({ ...prefs, theme: id })
          view.current?.focus()
        },
      }))}
    >
      <ThemeIcon />
    </Menu>
  )
  return (
    <Tooltip.Provider delayDuration={500}>
      <div
        className={'shell' + (focus ? ' focus' : '') + (desktop && mac ? ' mac' : '')}
        style={
          {
            '--text-size': prefs.size + 'px',
            '--leading': prefs.leading,
            '--measure': prefs.width + 'px',
          } as React.CSSProperties
        }
      >
        <Group orientation="horizontal" id="workspace">
          {hasSidebar && (
            <Panel id="sidebar" defaultSize="236px" minSize="195px" maxSize="360px">
              <aside className="sidebar">
                {desktop && mac && <div className="traffic" data-tauri-drag-region />}
                <div className="sidebar-head" data-tauri-drag-region>
                  <Menu label="文件菜单" wide items={files}>
                    <img src="/mark.png" alt="" />
                    HelloMark
                    <ChevronDown className="brand-chevron" />
                  </Menu>
                </div>
                <nav>
                  <button onClick={() => setFinder('快速打开')}>
                    <Zap />
                    快速打开<kbd>{mod}K</kbd>
                  </button>
                  {folder && (
                    <button onClick={() => setSearching(true)}>
                      <SearchCode />
                      全文搜索<kbd>{mod}⇧F</kbd>
                    </button>
                  )}
                  <button onClick={() => setFinder('最近打开')}>
                    <Clock3 />
                    最近打开
                  </button>
                  <button onClick={() => setFinder('收藏')}>
                    <Star />
                    收藏
                  </button>
                </nav>
                <ContextMenu
                  items={
                    desktop && folder
                      ? fileActions(
                          { id: folder, name: nameOf(folder), children: entries },
                          manage,
                          true,
                        )
                      : []
                  }
                >
                  <div className="file-heading">
                    <span className="ellipsis" title={folder}>
                      {folder ? nameOf(folder) : '文件'}
                    </span>
                    <IconButton title="新建文档" icon={Plus} onClick={newFile} />
                  </div>
                </ContextMenu>
                {!folder && file.id.startsWith('new:') ? (
                  <div className="files">
                    <button className="open-files" onClick={() => choosePath(!harmony)}>
                      <FolderOpen />
                      {harmony ? '打开文件' : '打开文件夹'}
                    </button>
                  </div>
                ) : (
                  <Files
                    key={treeVersion}
                    manage={manage}
                    folder={folder}
                    entries={folder ? entries : [{ id: file.id, name: nameOf(file.id) }]}
                    current={file.id}
                    setEntries={setEntries}
                    open={openId}
                    report={report}
                  />
                )}
                <div className="sidebar-footer">
                  <button className="settings" onClick={() => setDialog('settings')}>
                    <Settings />
                    设置
                  </button>
                  {updates?.availableVersion && (
                    <IconButton
                      className="update-button"
                      title={'在线更新 · v' + updates.availableVersion}
                      icon={CircleArrowUp}
                      onClick={checkUpdates}
                    />
                  )}
                  {themeMenu}
                </div>
              </aside>
            </Panel>
          )}
          {hasSidebar && <Separator className="divider" />}
          <Panel id="main" minSize="360px">
            <main ref={canvas} className={'canvas' + (!hasSidebar ? ' full' : '')}>
              <header data-tauri-drag-region>
                {!hasSidebar && !focus && (
                  <IconButton title="展开侧栏" icon={PanelLeft} onClick={() => setSidebar(true)} />
                )}
                {hasSidebar && (
                  <IconButton title="收起侧栏" icon={PanelLeft} onClick={() => setSidebar(false)} />
                )}
                <IconButton
                  title="后退"
                  icon={ArrowLeft}
                  disabled={history.index === 0}
                  onClick={() => openId(history.ids[history.index - 1], history.index - 1)}
                />
                <IconButton
                  title="前进"
                  icon={ArrowRight}
                  disabled={history.index >= history.ids.length - 1}
                  onClick={() => openId(history.ids[history.index + 1], history.index + 1)}
                />
                <div className="crumb ellipsis" data-tauri-drag-region>
                  {parent && !parent.startsWith('new:') && parent !== 'browser:' && (
                    <>
                      <span>{parent}</span>
                      <i>/</i>
                    </>
                  )}
                  {nameOf(file.id)}
                  {dirty && <b aria-label="未保存"> •</b>}
                </div>
                <div className="tools">
                  <IconButton title="查找和替换" icon={Search} onClick={find} />
                  {!hasSidebar && themeMenu}
                  <IconButton
                    title={focus ? '退出专注' : '专注模式'}
                    icon={focus ? Minimize : Maximize}
                    onClick={() => setFocus(!focus)}
                  />
                  {!focus && (
                    <IconButton
                      title="文档大纲"
                      icon={PanelRight}
                      onClick={() =>
                        narrow || !titles.length || floating
                          ? setFloating(!floating)
                          : setOutline(!outline)
                      }
                    />
                  )}
                  <Menu label="更多" items={more}>
                    <Ellipsis />
                  </Menu>
                </div>
              </header>
              <section className={showOutline ? 'body with-outline' : 'body'}>
                <Editor
                  key={session}
                  file={file}
                  viewRef={view}
                  source={source}
                  onEdit={onEdit}
                  restore={restoreEditor.current}
                  target={searchTarget.current}
                  onActive={trackSection}
                  onImage={(blob) => insertImage(blob).catch(report)}
                  headings={stats?.headings}
                  onLink={(url) => void follow(url).catch(report)}
                  onError={report}
                />
                {showOutline && (
                  <Outline
                    key={'outline-' + session}
                    titles={titles}
                    active={section}
                    select={(h) => jump(view.current!, h)}
                  />
                )}
                {floating && (
                  <Outline
                    titles={stats?.headings ?? []}
                    close={() => setFloating(false)}
                    select={(h) => {
                      setFloating(false)
                      jump(view.current!, h)
                    }}
                  />
                )}
              </section>
              <footer>
                <span>{stats ? stats.chars.toLocaleString() + ' 字' : '…'}</span>
                <i>·</i> UTF-8 <i>·</i>
                <button
                  aria-label={source ? '切换即时排版' : '切换源码模式'}
                  onClick={() => setSource(!source)}
                >
                  {source ? '源码' : 'Markdown'}
                  <CodeXml />
                </button>
              </footer>
            </main>
          </Panel>
        </Group>
        {searching && (
          <WorkspaceSearch
            folder={folder}
            close={() => setSearching(false)}
            select={(hit, query) => {
              setSearching(false)
              openId(hit.id, undefined, { line: hit.line, query })
            }}
          />
        )}
        {finder && (
          <Finder
            title={finder}
            files={paths}
            stars={stars}
            toggle={toggleStar}
            select={(id) => {
              setFinder(null)
              openId(id)
            }}
            close={() => setFinder(null)}
          />
        )}
        {dialog === 'updates' && updates && (
          <Modal title="在线更新" onClose={() => !updates.installing && setDialog(null)}>
            {updates.panel}
          </Modal>
        )}
        {dialog === 'settings' && (
          <Modal title="设置" onClose={() => setDialog(null)}>
            <div className="pref">
              主题
              <div className="theme-options" role="group" aria-label="主题">
                {themes.map(({ id, name, icon: Icon }) => (
                  <button
                    key={id}
                    aria-pressed={prefs.theme === id}
                    onClick={() => setPrefs({ ...prefs, theme: id })}
                  >
                    <Icon />
                    {name}
                  </button>
                ))}
              </div>
            </div>
            {(
              [
                ['size', '正文字号', 14, 24, 1, 'px'],
                ['leading', '正文行距', 1.4, 2.2, 0.05, ''],
                ['width', '正文宽度', 560, 960, 20, 'px'],
              ] as const
            ).map(([key, label, min, max, step, unit]) => (
              <label key={key} className="pref">
                {label}
                <input
                  type="range"
                  min={min}
                  max={max}
                  step={step}
                  value={prefs[key]}
                  onChange={(e) => setPrefs({ ...prefs, [key]: Number(e.target.value) })}
                />
                <span>
                  {prefs[key]}
                  {unit}
                </span>
              </label>
            ))}
            {desktop && (
              <label className="update-preference">
                <input
                  type="checkbox"
                  checked={prefs.saveImages}
                  onChange={(event) => setPrefs({ ...prefs, saveImages: event.target.checked })}
                />
                首次保存时将粘贴的图片存入 assets 文件夹
              </label>
            )}
            {updates?.preference}
            <div className="modal-actions">
              <button onClick={() => setPrefs(defaultPrefs)}>恢复默认</button>
              <button className="primary" onClick={() => setDialog(null)}>
                完成
              </button>
            </div>
          </Modal>
        )}
        {operation && (
          <FileAction
            op={operation}
            close={() => setOperation(null)}
            submit={(name) => editEntry(operation, name)}
          />
        )}
        {prompt && (
          <Modal title={prompt.title} onClose={() => setPrompt(null)}>
            <p>{prompt.message}</p>
            <div className="modal-actions">
              <button onClick={() => setPrompt(null)}>取消</button>
              {prompt.actions.map((a, i) => (
                <button
                  key={a.name}
                  className={i === prompt.actions.length - 1 ? 'primary' : ''}
                  onClick={() => {
                    setPrompt(null)
                    a.run()
                  }}
                >
                  {a.name}
                </button>
              ))}
            </div>
          </Modal>
        )}
        {notice && (
          <div className="notice" role="status">
            {notice}
          </div>
        )}
      </div>
    </Tooltip.Provider>
  )
}
