import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import type { Text, ChangeDesc } from '@codemirror/state'
import { EditorView, type ViewUpdate } from '@codemirror/view'
import { openSearchPanel } from '@codemirror/search'
import * as Tooltip from '@radix-ui/react-tooltip'
import { Group, Panel, Separator } from 'react-resizable-panels'
import {
  ArrowLeft,
  ArrowRight,
  ChevronDown,
  Clock3,
  CodeXml,
  Ellipsis,
  Maximize,
  Minimize,
  PanelLeft,
  PanelRight,
  Plus,
  Search,
  SearchCode,
  Settings,
  Star,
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
  guide,
  desktop,
  harmony,
  loadFile,
  listFolder,
  mac,
  mod,
  welcome,
  writeFile,
  type Entry,
  type FileData,
  isLocal,
  exportHTML,
} from './files'
import { IconButton, Menu, Modal, type Action } from './ui/Controls'
import { useUpdates } from './ui/Updates'
import { Files, Finder, flatten, type FinderMode } from './ui/Files'
import { findSection, Outline, WorkspaceSearch } from './ui/Navigation'
import { getDraft, setDraft } from './draft'

const loadList = (key: string): string[] => JSON.parse(localStorage.getItem(key) ?? '[]')
function saveList(key: string, ids: string[]) {
  // External documents can be reopened only while the picker grant is alive.
  const persistent = harmony ? ids.filter((id) => id.startsWith(guide)) : ids
  localStorage.setItem(key, JSON.stringify(persistent))
}
const defaultPrefs = { size: 17, width: 760, leading: 1.75 }
const initial = await loadFile(welcome)
const exampleFiles = await listFolder(guide)
type Prompt = { title: string; message: string; actions: Action[] }

export default function App() {
  const view = useRef<EditorView | null>(null)
  const [file, setFile] = useState(initial)
  const [session, setSession] = useState(0)
  const [dirty, setDirty] = useState(false)
  const updates = useUpdates(dirty)
  const [source, setSource] = useState(false)
  const [folder, setFolder] = useState(guide)
  const [entries, setEntries] = useState(exampleFiles)
  const [stats, setStats] = useState<{ headings: Heading[]; chars: number } | null>(null)
  const offset = useRef(0)
  const [section, setSection] = useState(0)
  const cache = useRef(new Map<string, { file: FileData; editor: ReturnType<typeof captureSession> }>())
  const restoreEditor = useRef<ReturnType<typeof captureSession> | undefined>(undefined)
  const searchTarget = useRef<SearchTarget | undefined>(undefined)
  const worker = useRef<Worker | null>(null)
  const revision = useRef(0)
  const analysisTimer = useRef(0)
  const pending = useRef<{ before: Text; changes: ChangeDesc } | null>(null)
  const [sidebar, setSidebar] = useState(innerWidth >= 850)
  const [outline, setOutline] = useState(true)
  const [floating, setFloating] = useState(false)
  const canvas = useRef<HTMLElement>(null)
  const [narrow, setNarrow] = useState(false)
  const [searching, setSearching] = useState(false)
  const [focus, setFocus] = useState(false)
  const [finder, setFinder] = useState<FinderMode | null>(null)
  const [settings, setSettings] = useState(false)
  const [prefs, setPrefs] = useState<typeof defaultPrefs>(
    () => JSON.parse(localStorage.getItem('prefs') ?? 'null') ?? defaultPrefs,
  )
  const [recent, setRecent] = useState(() => loadList('recent'))
  const [stars, setStars] = useState(() => loadList('stars'))
  const [prompt, setPrompt] = useState<Prompt | null>(null)
  const [notice, setNotice] = useState('')
  const [history, setHistory] = useState({ ids: [welcome], index: 0 })
  const timer = useRef(0)
  const draftTimer = useRef(0)
  const saved = useRef<Text | null>(null)
  const recovered = useRef(false)
  const active = useRef(file)
  active.current = file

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
    if (pending.current) pending.current.changes = pending.current.changes.composeDesc(changes)
    else pending.current = { before: startState.doc, changes }
    analysisTimer.current = window.setTimeout(() => {
      const batch = pending.current!
      pending.current = null
      worker.current!.postMessage({ revision: id, ...analysisInput(batch.before, doc, batch.changes) })
    }, 100)
    draftTimer.current = window.setTimeout(() => {
      setDraft(changed ? { ...active.current, text: doc.toString() } : null).catch(report)
    }, 700)
  }
  function discard() {
    clearTimeout(draftTimer.current)
    setDraft(null).catch(report)
  }
  async function save(as = false): Promise<boolean> {
    const doc = view.current!.state.doc
    if (!as && !dirty && (isLocal(file.id) || file.id.startsWith('harmony:'))) {
      notify('已保存')
      return true
    }
    try {
      const result = await writeFile(file, doc.toString(), as, folder)
      if (!result) return false
      saved.current = doc
      recovered.current = false
      active.current = result
      setFile(result)
      remember(result.id)
      setHistory((prev) => ({
        ...prev,
        ids: prev.ids.map((v, i) => (i === prev.index ? result.id : v)),
      }))
      const changed = !view.current!.state.doc.eq(doc)
      setDirty(changed)
      if (!changed) discard()
      if (folder !== guide && result.id !== file.id) refreshFolder()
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
  function openId(id: string, index?: number, target?: SearchTarget) {
    setFinder(null)
    if (target && id === file.id) jumpToMatch(view.current!, target)
    if (!id || id === file.id) return
    confirmLeave(() =>
      loadFile(id, cache.current.get(id)?.file)
        .then((doc) => load(doc, index, false, target))
        .catch(report),
    )
  }
  function refreshFolder() {
    listFolder(folder).then(setEntries).catch(report)
  }
  async function changeFolder(path: string) {
    const items = await listFolder(path)
    setEntries(items)
    setFolder(path)
    setSidebar(true)
    const first = path === guide ? welcome : items.find((i) => !i.children)?.id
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
  function find() {
    openSearchPanel(view.current!)
  }
  function newFile() {
    confirmLeave(() => load(blank()))
  }
  function checkUpdates() {
    setSettings(true)
    void updates?.checkNow()
  }
  async function insertImage(blob: File) {
    if (!isLocal(file.id) && !(await save(true))) return
    const id = active.current.id
    if (!isLocal(id)) return
    const extension = blob.type.split('/')[1].replace('jpeg', 'jpg')
    const path = await invoke<string>('save_image', {
      document: id,
      bytes: Array.from(new Uint8Array(await blob.arrayBuffer())),
      extension,
    })
    const editor = view.current!
    if (active.current.id === id)
      editor.dispatch(editor.state.replaceSelection('![' + (blob.name || '图片') + '](' + path + ')'))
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
      if (prompt || settings || finder || searching) return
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
      if (e.isComposing || finder || settings || prompt || searching) return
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
          if (e.shiftKey) setSearching(true)
          else find()
          break
        case ',':
          setSettings(true)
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
    { name: '新建文档', shortcut: mod + 'N', run: newFile },
    { name: '打开文件…', shortcut: mod + 'O', run: () => choosePath() },
    ...(harmony ? [] : [{ name: '打开文件夹…', shortcut: mod + '⇧O', run: () => choosePath(true) }]),
  ]
  const more: (Action | null)[] = [
    ...files,
    null,
    { name: '保存', shortcut: mod + 'S', run: () => save() },
    { name: '另存为…', shortcut: mod + '⇧S', run: () => save(true) },
    ...(desktop
      ? [
          {
            name: '导出 HTML…',
            run: () => exportHTML(file, view.current!.state.doc.toString()).catch(report),
          },
        ]
      : []),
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
    ...(updates ? [{ name: updates.available ? '查看更新…' : '检查更新…', run: checkUpdates }] : []),
    { name: '设置', shortcut: mod + ',', run: () => setSettings(true) },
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
                  <Menu
                    label="文件菜单"
                    wide
                    items={[
                      ...files,
                      null,
                      {
                        name: '示例文档',
                        run: () => confirmLeave(() => changeFolder(guide).catch(report)),
                      },
                    ]}
                  >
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
                  <button onClick={() => setSearching(true)}>
                    <SearchCode />
                    全文搜索<kbd>{mod}⇧F</kbd>
                  </button>
                  <button onClick={() => setFinder('最近打开')}>
                    <Clock3 />
                    最近打开
                  </button>
                  <button onClick={() => setFinder('收藏')}>
                    <Star />
                    收藏
                  </button>
                </nav>
                <div className="file-heading">
                  <span className="ellipsis" title={folder === guide ? '示例文档' : folder}>
                    {folder === guide ? '文件' : nameOf(folder)}
                  </span>
                  <IconButton title="新建文档" icon={Plus} onClick={newFile} />
                </div>
                <Files
                  folder={folder}
                  entries={entries}
                  current={file.id}
                  setEntries={setEntries}
                  open={openId}
                  report={report}
                />
                <button className="settings" onClick={() => setSettings(true)}>
                  <Settings />
                  设置<kbd>{updates?.available ? '有新版本' : mod + ','}</kbd>
                </button>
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
              <section className="body">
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
        {settings && (
          <Modal title="设置" onClose={() => !updates?.installing && setSettings(false)}>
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
            {updates?.panel}
            <div className="modal-actions">
              <button onClick={() => setPrefs(defaultPrefs)}>恢复默认</button>
              <button
                className="primary"
                disabled={updates?.installing}
                onClick={() => setSettings(false)}
              >
                完成
              </button>
            </div>
          </Modal>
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
