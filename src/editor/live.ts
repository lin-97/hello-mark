import { Compartment, EditorState, Range, StateEffect, StateField } from '@codemirror/state'
import { Decoration, EditorView, ViewPlugin, type ViewUpdate } from '@codemirror/view'
import { syntaxTree } from '@codemirror/language'
import { CodeBlock, Picture, TableBlock, TaskBox } from './widgets'
import { isLocal } from '../files'

export const mode = new Compartment()
const viewport = StateEffect.define<{ from: number; to: number }>()
const composition = StateEffect.define<boolean>()

function decorate(state: EditorState, start: number, end: number, path: string) {
  const { doc, selection } = state
  const marks: Range<Decoration>[] = []
  const lineStyle = (at: number, cls: string) =>
    marks.push(Decoration.line({ class: cls }).range(doc.lineAt(at).from))
  const hide = (a: number, b: number) => {
    if (b > a) marks.push(Decoration.replace({}).range(a, b))
  }
  const style = (a: number, b: number, cls: string) => {
    if (b > a) marks.push(Decoration.mark({ class: cls }).range(a, b))
  }
  const { from: selFrom, to: selTo } = selection.main
  const from = Math.min(doc.length, start),
    to = Math.min(doc.length, end)
  const active = (a: number, b: number) => selTo > a && selFrom < b
  for (let i = doc.lineAt(from).number, last = doc.lineAt(to).number; i <= last; i++) {
    const line = doc.line(i)
    if (line.length === 0 && line.from !== selFrom) lineStyle(line.from, 'md-gap')
  }
  syntaxTree(state).iterate({
    from,
    to,
    enter(ref) {
      const { name, from: a, to: b } = ref
      const node = ref.node
      if (/^ATXHeading[1-6]$/.test(name)) {
        lineStyle(a, 'md-h' + name.at(-1))
        const prefix = node.firstChild!
        if (!active(a, b)) hide(a, Math.min(prefix.to + 1, b))
      } else if (name === 'FencedCode') {
        const closing = node.lastChild
        if (
          active(a, b) ||
          !closing ||
          closing.name !== 'CodeMark' ||
          closing.from === a ||
          doc.lineAt(a).from !== a
        ) {
          const first = Math.max(doc.lineAt(a).number, doc.lineAt(from).number)
          const last = Math.min(doc.lineAt(b).number, doc.lineAt(to).number)
          for (let i = first; i <= last; i++) lineStyle(doc.line(i).from, 'md-code-line')
        } else {
          const first = doc.lineAt(a).to + 1
          const fence = doc.sliceString(a, b)
          const end = Math.max(first, doc.lineAt(closing.from).from - 1)
          const widget = new CodeBlock(a, fence, first - a, end - a, node.toTree())
          marks.push(Decoration.replace({ block: true, widget }).range(a, b))
        }
        return false
      } else if (name === 'Table' && !active(a, b) && doc.lineAt(a).from === a) {
        marks.push(
          Decoration.replace({ block: true, widget: new TableBlock(a, doc.sliceString(a, b)) }).range(
            a,
            b,
          ),
        )
        return false
      } else if (name === 'ListItem') {
        const task = node.getChild('Task')?.getChild('TaskMarker')
        if (task && !active(a, task.to)) {
          marks.push(
            Decoration.replace({
              widget: new TaskBox(
                task.from,
                doc.sliceString(task.from + 1, task.from + 2).toLowerCase() === 'x',
              ),
            }).range(a, task.to),
          )
        } else if (!task && !active(a, a + 2) && /^[-*+]$/.test(doc.sliceString(a, a + 1))) {
          style(a, a + 1, 'md-bullet')
        }
        lineStyle(a, 'md-list')
      } else if (name === 'QuoteMark') {
        lineStyle(a, 'md-quote')
        if (!active(a, a + 2)) hide(a, b)
      } else if (name === 'HorizontalRule' && !active(a, b)) {
        lineStyle(a, 'md-rule')
      } else if (
        name === 'StrongEmphasis' ||
        name === 'Emphasis' ||
        name === 'Strikethrough' ||
        name === 'InlineCode'
      ) {
        style(a, b, 'md-' + name)
        if (!active(a, b) && node.firstChild && node.lastChild) {
          hide(a, node.firstChild.to)
          hide(node.lastChild.from, b)
        }
      } else if (name === 'Link') {
        const end = node.getChildren('LinkMark')[1]
        style(a, b, 'md-link')
        if (end && !active(a, b)) {
          hide(a, a + 1)
          hide(end.from, b)
        }
      } else if (name === 'Image' && !active(a, b) && isLocal(path)) {
        const url = node.getChild('URL')
        if (url) {
          const src = doc.sliceString(url.from, url.to)
          if (!src.includes('://')) {
            marks.push(
              Decoration.replace({
                widget: new Picture(a, path, src, doc.sliceString(a + 2, url.from - 2)),
              }).range(a, b),
            )
          }
        }
        return false
      }
    },
  })
  return Decoration.set(marks, true)
}

// Block replacements must be supplied by state before CodeMirror measures the viewport.
export function live(path: string) {
  const field = StateField.define({
    create(state) {
      return { from: 0, to: 16000, composing: false, decorations: decorate(state, 0, 16000, path) }
    },
    update(value, tr) {
      let { from, to, composing } = value
      for (const effect of tr.effects) {
        if (effect.is(viewport)) ({ from, to } = effect.value)
        if (effect.is(composition)) composing = effect.value
      }
      if (composing) return { ...value, composing, decorations: value.decorations.map(tr.changes) }
      if (
        !tr.docChanged &&
        !tr.selection &&
        !value.composing &&
        from === value.from &&
        to === value.to &&
        syntaxTree(tr.startState) === syntaxTree(tr.state)
      )
        return value
      return { from, to, composing, decorations: decorate(tr.state, from, to, path) }
    },
    provide: (f) => EditorView.decorations.from(f, (v) => v.decorations),
  })
  const syncViewport = ViewPlugin.fromClass(
    class {
      frame = 0
      constructor(readonly view: EditorView) {
        this.refresh()
      }
      update(update: ViewUpdate) {
        if (update.viewportChanged) this.refresh()
      }
      refresh() {
        const { from, to } = this.view.viewport
        const range = this.view.state.field(field)
        if (
          (range.from === 0 || from - range.from > 1000) &&
          (range.to >= this.view.state.doc.length || range.to - to > 1000)
        )
          return
        cancelAnimationFrame(this.frame)
        this.frame = requestAnimationFrame(() => {
          const { from, to } = this.view.viewport
          this.view.dispatch({ effects: viewport.of({ from: Math.max(0, from - 6000), to: to + 6000 }) })
        })
      }
      destroy() {
        cancelAnimationFrame(this.frame)
      }
    },
  )
  return [
    field,
    syncViewport,
    EditorView.domEventHandlers({
      compositionstart(_, view) {
        view.dispatch({ effects: composition.of(true) })
      },
      compositionend(_, view) {
        view.dispatch({ effects: composition.of(false) })
      },
    }),
  ]
}
