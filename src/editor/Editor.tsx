import { useLayoutEffect, useRef, useState } from 'react'
import { EditorState, Prec, Text } from '@codemirror/state'
import { EditorView, keymap, lineNumbers, placeholder, type ViewUpdate } from '@codemirror/view'
import { defaultKeymap, history, historyField, historyKeymap, indentWithTab } from '@codemirror/commands'
import { markdown, markdownLanguage } from '@codemirror/lang-markdown'
import { search, searchKeymap } from '@codemirror/search'
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { cancelHighlight, codeHighlight, fencedLanguage } from './highlight'
import { tags } from '@lezer/highlight'
import { Bold, Code, Italic, Link, Strikethrough } from 'lucide-react'
import { live, mode } from './live'
import { liveTables } from './TableBlock'
import { blockKeys, blockMenu } from './blocks'
import { updateContents } from './Contents'
import { ContextMenu } from '../ui/Context'
import { mac } from '../files'
import type { FileData } from '../files'
import type { Heading } from '../document'
import './editor.css'

const markdownStyle = HighlightStyle.define([
  { tag: [tags.strong, tags.heading], fontWeight: '600' },
  { tag: [tags.meta], color: 'var(--muted)' },
  { tag: tags.emphasis, fontStyle: 'italic' },
  { tag: tags.link, textDecoration: 'underline' },
])

export function format(view: EditorView, left: string, right = left) {
  const { doc, selection } = view.state
  const { from, to } = selection.main
  const text = doc.sliceString(from, to)
  const unwrap =
    from >= left.length &&
    doc.sliceString(from - left.length, from) === left &&
    doc.sliceString(to, to + right.length) === right
  const anchor = unwrap ? from - left.length : from + left.length
  view.dispatch({
    changes: unwrap
      ? { from: anchor, to: to + right.length, insert: text }
      : { from, to, insert: left + text + right },
    selection: { anchor, head: anchor + text.length },
    userEvent: 'input.format',
  })
  view.focus()
  return true
}

const sourceMode = [
  markdown({ base: markdownLanguage, codeLanguages: fencedLanguage }),
  lineNumbers(),
  syntaxHighlighting(markdownStyle),
  EditorView.editorAttributes.of({ class: 'source-mode' }),
]
const liveMarkdown = markdown({
  base: markdownLanguage,
  codeLanguages: fencedLanguage,
  extensions: liveTables,
})
function editorMode(source: boolean, path: string) {
  return source ? sourceMode : [liveMarkdown, live(path)]
}
const actions = [
  ['加粗', Bold, '**'],
  ['斜体', Italic, '*'],
  ['删除线', Strikethrough, '~~'],
  ['行内代码', Code, '`'],
  ['链接', Link, '[', '](https://)'],
] as const

export function captureSession(view: EditorView) {
  const { doc, selection } = view.state
  return { doc, selection, history: view.state.field(historyField), scroll: view.scrollSnapshot() }
}

export type SearchTarget = { line: number; query: string }

type Props = {
  file: FileData
  source: boolean
  viewRef: React.RefObject<EditorView | null>
  onEdit: (update: ViewUpdate) => void
  restore?: ReturnType<typeof captureSession>
  target?: SearchTarget
  onActive: (offset: number) => void
  onImage: (blob: File) => void
  onLink: (url: string) => void
  onError: (error: unknown) => void
  headings?: Heading[]
}

export function Editor(props: Props) {
  const parent = useRef<HTMLDivElement>(null)
  const latest = useRef(props)
  latest.current = props
  const [tool, setTool] = useState<{ left: number; top: number } | null>(null)
  const { file, source, viewRef, restore } = props

  useLayoutEffect(() => {
    let frame = 0
    function refresh(view: EditorView) {
      cancelAnimationFrame(frame)
      frame = requestAnimationFrame(() => {
        const { from, to, empty } = view.state.selection.main
        latest.current.onActive(view.lineBlockAtHeight(view.scrollDOM.scrollTop + 70).from)
        if (empty || latest.current.source || !view.hasFocus) {
          setTool(null)
          return
        }
        const a = view.coordsAtPos(from),
          b = view.coordsAtPos(to)
        if (!a || !b) {
          setTool(null)
          return
        }
        const top = view.scrollDOM.getBoundingClientRect().top
        setTool({
          left: Math.max(100, Math.min(innerWidth - 100, (a.left + b.right) / 2)),
          top: a.top > top + 45 ? a.top - 42 : b.bottom + 5,
        })
      })
    }
    const state = EditorState.create({
      // File input has already been normalized to LF in decodeText.
      doc: restore?.doc ?? Text.of(file.text.split('\n')),
      selection: restore?.selection,
      extensions: [
        history(),
        restore ? historyField.init(() => restore.history) : [],
        EditorView.lineWrapping,
        placeholder('开始写作…'),
        EditorView.contentAttributes.of({ 'aria-label': 'Markdown 编辑区', spellcheck: 'false' }),
        syntaxHighlighting(codeHighlight),
        keymap.of([...defaultKeymap, ...historyKeymap, ...searchKeymap, indentWithTab]),
        Prec.highest(
          keymap.of([
            ...blockKeys,
            { key: 'Mod-b', run: (v) => format(v, '**') },
            { key: 'Mod-i', run: (v) => format(v, '*') },
          ]),
        ),
        search({ top: true }),
        EditorState.phrases.of({
          Find: '查找',
          Replace: '替换',
          next: '下一个',
          previous: '上一个',
          all: '全选',
          replace: '替换',
          'replace all': '全部替换',
          'match case': '区分大小写',
          regexp: '正则',
          'by word': '全词',
          close: '关闭',
          'Go to line': '跳转到行',
        }),
        mode.of(editorMode(source, file.id)),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            cancelHighlight(update.startState.doc)
            latest.current.onEdit(update)
          }
          if (update.selectionSet || update.docChanged || update.focusChanged || update.viewportChanged)
            refresh(update.view)
        }),
        EditorView.domEventHandlers({
          mousedown(e) {
            if (e.button !== 0 || !(mac ? e.metaKey : e.ctrlKey)) return false
            const href = (e.target as Element).closest<HTMLElement>('[data-href]')?.dataset.href
            if (!href) return false
            e.preventDefault()
            latest.current.onLink(href)
            return true
          },
          drop(e, view) {
            const files = Array.from(e.dataTransfer?.files ?? []).filter((f) =>
              f.type.startsWith('image/'),
            )
            if (!files.length) return false
            e.preventDefault()
            const anchor = view.posAtCoords({ x: e.clientX, y: e.clientY })
            if (anchor != null) view.dispatch({ selection: { anchor } })
            for (const file of files) latest.current.onImage(file)
            return true
          },
          scroll(_, view) {
            refresh(view)
          },
          paste(e, view) {
            const data = e.clipboardData
            if (!data) return false
            const html = data.getData('text/html')
            if (
              !latest.current.source &&
              html &&
              /<(?:h[1-6]|p|a|strong|b|i|em|pre|code|ul|ol|blockquote|table|del|img)\b/i.test(html) &&
              !data.files.length
            ) {
              const plain = data.getData('text/plain')
              const { doc, selection } = view.state
              e.preventDefault()
              void import('./paste')
                .then(({ pastedMarkdown }) => {
                  if (viewRef.current !== view) return
                  if (view.state.doc !== doc || !view.state.selection.eq(selection))
                    throw Error('选区已变化，请重新粘贴')
                  view.dispatch({
                    ...view.state.replaceSelection(pastedMarkdown(html) || plain),
                    userEvent: 'input.paste',
                    scrollIntoView: true,
                  })
                })
                .catch(latest.current.onError)
              return true
            }
            const image =
              Array.from(data.files).find((f) => f.type.startsWith('image/')) ??
              Array.from(data.items)
                .find((item) => item.kind === 'file' && item.type.startsWith('image/'))
                ?.getAsFile()
            if (image) {
              e.preventDefault()
              latest.current.onImage(image)
              return true
            }
            return false
          },
        }),
      ],
    })
    const view = new EditorView({
      state,
      parent: parent.current!,
      scrollTo: props.target ? undefined : restore?.scroll,
    })
    viewRef.current = view
    if (props.target) jumpToMatch(view, props.target)
    view.focus()
    refresh(view)
    return () => {
      cancelAnimationFrame(frame)
      cancelHighlight(view.state.doc)
      viewRef.current = null
      view.destroy()
    }
  }, [])

  const previous = useRef({ source, path: file.id })
  useLayoutEffect(() => {
    if (previous.current.source === source && previous.current.path === file.id) return
    previous.current = { source, path: file.id }
    const view = viewRef.current!
    view.dispatch({
      effects: [view.scrollSnapshot(), mode.reconfigure(editorMode(source, file.id))],
    })
    setTool(null)
    view.focus()
  }, [source, file.id, viewRef])
  useLayoutEffect(() => {
    if (viewRef.current && props.headings) updateContents(viewRef.current, props.headings)
  }, [props.headings, viewRef])

  return (
    <ContextMenu items={blockMenu(() => viewRef.current!)}>
      <div
        className="editor-area"
        ref={parent}
        onContextMenu={(event) => {
          if ((event.target as Element).closest('.table-widget,input,button')) event.stopPropagation()
        }}
      >
        {tool && (
          <div className="format-bar" style={tool} onMouseDown={(e) => e.preventDefault()}>
            {actions.map(([title, Icon, left, right]) => (
              <button
                key={title}
                title={title}
                aria-label={title}
                onClick={() => format(viewRef.current!, left, right)}
              >
                <Icon size={15} />
              </button>
            ))}
          </div>
        )}
      </div>
    </ContextMenu>
  )
}

export function jumpToMatch(view: EditorView, { line, query }: SearchTarget) {
  const row = view.state.doc.line(Math.min(line, view.state.doc.lines))
  const start = row.text.toLowerCase().indexOf(query.toLowerCase())
  const anchor = row.from + Math.max(0, start)
  const head = start < 0 ? anchor : Math.min(row.to, anchor + query.length)
  view.dispatch({
    selection: { anchor, head },
    effects: EditorView.scrollIntoView(anchor, { y: 'center' }),
  })
  view.focus()
}

export function jump(view: EditorView, heading: Heading) {
  const anchor = Math.min(heading.from, view.state.doc.length)
  view.dispatch({
    selection: { anchor },
    effects: EditorView.scrollIntoView(anchor, { y: 'start', yMargin: 25 }),
  })
  view.focus()
}
