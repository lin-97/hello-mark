import {
  Compartment,
  EditorState,
  Range,
  StateEffect,
  StateField,
  type Transaction,
} from '@codemirror/state'
import {
  Decoration,
  EditorView,
  ViewPlugin,
  type ViewUpdate,
  type DecorationSet,
} from '@codemirror/view'
import { syntaxTree } from '@codemirror/language'
import { CodeBlock, CopyFence, Picture, TaskBox } from './widgets'
import { TableBlock } from './TableBlock'
import { Contents } from './Contents'
import { isLocal } from '../files'

export const mode = new Compartment()
const viewport = StateEffect.define<{ from: number; to: number }>()
const composition = StateEffect.define<boolean>()
const pointer = StateEffect.define<boolean>()

function decorate(
  state: EditorState,
  start: number,
  end: number,
  path: string,
  selection = state.selection.main,
) {
  const { doc } = state
  const marks: Range<Decoration>[] = []
  const lineStyle = (at: number, cls: string) =>
    marks.push(Decoration.line({ class: cls }).range(doc.lineAt(at).from))
  const hide = (a: number, b: number) => {
    if (b > a) marks.push(Decoration.replace({}).range(a, b))
  }
  const style = (a: number, b: number, cls: string) => {
    if (b > a) marks.push(Decoration.mark({ class: cls }).range(a, b))
  }
  const { from: selFrom, to: selTo } = selection
  const from = Math.min(doc.length, start),
    to = Math.min(doc.length, end)
  const active = (a: number, b: number) => selTo > a && selFrom < b
  // A caret in visible text must not reveal a prefix or a URL and move the
  // clicked glyph. Only expose syntax when the caret enters the marker itself.
  const editingMarker = (a: number, b: number) => selection.empty && active(a, b)
  function hideInline(a: number, start: number, end: number, b: number) {
    if (editingMarker(a, start) || editingMarker(end, b)) return
    // Relative lengths remain valid when edits above move the decorations.
    marks.push(
      Decoration.replace({ opensInline: b - a }).range(a, start),
      Decoration.replace({ closesInline: b - a }).range(end, b),
    )
  }
  for (let i = doc.lineAt(from).number, last = doc.lineAt(to).number; i <= last; i++) {
    const line = doc.line(i)
    if (line.length === 0 && doc.length > 0) lineStyle(line.from, 'md-gap')
  }
  syntaxTree(state).iterate({
    from,
    to,
    enter(ref) {
      const { name, from: a, to: b } = ref
      const node = ref.node
      if (
        name === 'Paragraph' &&
        b - a === 5 &&
        !active(a, b) &&
        doc.lineAt(a).from === a &&
        doc.sliceString(a, b).toLowerCase() === '[toc]'
      ) {
        marks.push(Decoration.replace({ block: true, widget: new Contents() }).range(a, b))
        return false
      } else if (/^ATXHeading[1-6]$/.test(name)) {
        lineStyle(a, 'md-h' + name.at(-1))
        const start = Math.min(node.firstChild!.to + 1, b)
        if (!editingMarker(a, start)) hide(a, start)
      } else if (name === 'FencedCode') {
        const closing = node.lastChild
        const opening = doc.lineAt(a)
        const lastLine = doc.lineAt(b).number
        const lines = lastLine - opening.number
        const windowed = lines > 160 || b - a > 16000
        const complete = closing?.name === 'CodeMark' && closing.from !== a && opening.from === a
        // ArrowDown from a long line can land at the end of the closing fence.
        const preview = complete && !active(a, b) && !(selection.empty && selFrom === b)
        if (windowed || !preview) {
          const first = Math.max(opening.number, doc.lineAt(from).number)
          const last = Math.min(lastLine, doc.lineAt(to).number)
          for (let i = first; i <= last; i++) {
            const line = doc.line(i)
            const edge = i === opening.number || i === lastLine
            if (!windowed || !complete || (edge && !preview)) lineStyle(line.from, 'md-code-line')
            else if (edge) {
              lineStyle(line.from, 'md-code-cap')
              if (i === opening.number) {
                marks.push(Decoration.replace({ widget: new CopyFence(lines) }).range(a, opening.to))
              } else hide(line.from, line.to)
            } else {
              marks.push(
                Decoration.line({
                  class: 'md-code-line md-numbered',
                  attributes: { 'data-line': String(i - opening.number) },
                }).range(line.from),
              )
            }
          }
        } else {
          const first = opening.to + 1
          const fence = doc.sliceString(a, b)
          const end = Math.max(first, doc.lineAt(closing.from).from - 1)
          const widget = new CodeBlock(fence, first - a, end - a, node.toTree())
          marks.push(Decoration.replace({ block: true, widget }).range(a, b))
        }
        return false
      } else if (name === 'Table' && !active(a, b) && doc.lineAt(a).from === a) {
        marks.push(
          Decoration.replace({ block: true, widget: new TableBlock(doc.sliceString(a, b)) }).range(a, b),
        )
        return false
      } else if (name === 'ListItem') {
        const task = node.getChild('Task')?.getChild('TaskMarker')
        if (task && !active(a, task.to)) {
          marks.push(
            Decoration.replace({
              widget: new TaskBox(
                task.from - a,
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
        if (!editingMarker(a, b)) hide(a, b)
      } else if (name === 'HorizontalRule' && !active(a, b)) {
        lineStyle(a, 'md-rule')
      } else if (
        name === 'StrongEmphasis' ||
        name === 'Emphasis' ||
        name === 'Strikethrough' ||
        name === 'InlineCode'
      ) {
        style(a, b, 'md-' + name)
        const opening = node.firstChild
        const closing = node.lastChild
        if (opening && closing) hideInline(a, opening.to, closing.from, b)
      } else if (name === 'Link') {
        const end = node.getChildren('LinkMark')[1]
        const url = node.getChild('URL')
        if (url)
          marks.push(
            Decoration.mark({
              class: 'md-link',
              attributes: {
                'data-href': doc.sliceString(url.from, url.to).replace(/^<|>$/g, ''),
                title: '⌘ / Ctrl + 单击打开链接',
              },
            }).range(a, b),
          )
        else style(a, b, 'md-link')
        if (end) hideInline(a, a + 1, end.from, b)
      } else if (name === 'Image') {
        const url = node.getChild('URL')
        if (url && !active(a, b)) {
          const src = doc.sliceString(url.from, url.to)
          const embedded = /^data:image\/(png|jpeg|gif|webp);base64,/i.test(src)
          const remote = /^https?:\/\//i.test(src)
          const local = isLocal(path) && !src.includes(':')
          if (embedded || remote || local) {
            marks.push(
              Decoration.replace({
                widget: new Picture(
                  path,
                  src,
                  doc.sliceString(a + 2, url.from - 2),
                  embedded || remote,
                ),
              }).range(a, b),
            )
          }
        }
        return false
      }
    },
  })
  return marks
}

type Span = { from: number; to: number }

// A change to a marker can affect the enclosing block and adjoining lines
// (for example, a table separator makes the preceding line a header).
function blockSpan(state: EditorState, from: number, to: number, edit: boolean): Span {
  const { doc } = state
  const first = doc.lineAt(from),
    last = doc.lineAt(to)
  let a = edit && first.number > 1 ? doc.line(first.number - 1).from : first.from
  let b = edit && last.number < doc.lines ? doc.line(last.number + 1).to : last.to
  const tree = syntaxTree(state)
  function enclosing(pos: number, side: -1 | 1) {
    let node = tree.resolve(pos, side)
    while (node.parent?.parent && node.name !== 'ListItem') node = node.parent
    return node.parent ? node : null
  }
  a = Math.min(a, enclosing(a, 1)?.from ?? a)
  b = Math.max(b, enclosing(b, -1)?.to ?? b)
  return { from: a, to: b }
}

function patchDecorations(
  tr: Transaction,
  decorations: DecorationSet,
  window: Span,
  path: string,
  previous: Span,
) {
  const dirty: Span[] = []
  const { changes, startState, state } = tr
  const add = (range: Span) => {
    if (range.to < window.from || range.from > window.to) return
    dirty.push({ from: Math.max(window.from, range.from), to: Math.min(window.to, range.to) })
  }
  function oldBlock(from: number, to: number, edit: boolean) {
    const old = blockSpan(startState, from, to, edit)
    add({ from: changes.mapPos(old.from, -1), to: changes.mapPos(old.to, 1) })
  }
  changes.iterChangedRanges((a, b, c, d) => {
    oldBlock(a, b, true)
    add(blockSpan(state, c, d, true))
  })
  const current = state.selection.main
  if (previous.from !== current.from || previous.to !== current.to) {
    oldBlock(previous.from, previous.to, false)
    add(blockSpan(state, current.from, current.to, false))
  }
  dirty.sort((a, b) => a.from - b.from)
  const merged: Span[] = []
  for (const part of dirty) {
    const end = merged.at(-1)
    if (end && end.to >= part.from) end.to = Math.max(end.to, part.to)
    else merged.push(part)
  }
  let result = decorations.map(changes)
  for (const { from, to } of merged) {
    result = result.update({
      filterFrom: from,
      filterTo: to,
      filter: (a, b) => b < from || a > to,
      add: decorate(state, from, to, path),
      sort: true,
    })
  }
  return result
}

// Block replacements must be supplied by state before CodeMirror measures the viewport.
export function live(path: string) {
  const field = StateField.define({
    create(state) {
      return {
        from: 0,
        to: Math.min(16000, state.doc.length),
        composing: false,
        dragging: false,
        layoutSelection: state.selection.main,
        decorations: Decoration.set(decorate(state, 0, 16000, path), true),
      }
    },
    update(value, tr) {
      let { from, to, composing, dragging } = value
      let rebuild = false
      if (tr.docChanged) {
        from = tr.changes.mapPos(from, -1)
        to = tr.changes.mapPos(to, 1)
        // Large pastes must not grow the decoration buffer to the entire file.
        if (to - from > Math.max(24000, value.to - value.from + 6000)) {
          to = from + 16000
          rebuild = true
        }
      }
      for (const effect of tr.effects) {
        if (effect.is(viewport)) {
          from = effect.value.from
          to = Math.min(tr.state.doc.length, effect.value.to)
          rebuild = true
        }
        if (effect.is(composition)) composing = effect.value
        if (effect.is(pointer)) dragging = effect.value
      }
      if (composing)
        return { ...value, composing, from, to, decorations: value.decorations.map(tr.changes) }
      const treeUpdated = !tr.docChanged && syntaxTree(tr.startState) !== syntaxTree(tr.state)
      // Keep the layout used for hit testing during and after a drag. Revealing
      // Markdown under a range can rewrap links or expand whole blocks on release.
      const current = tr.state.selection.main
      const keepLayout =
        !tr.docChanged &&
        (dragging || (!current.empty && (!tr.selection || tr.isUserEvent('select.pointer'))))
      const layoutSelection = keepLayout ? value.layoutSelection : current
      if (
        !tr.docChanged &&
        !treeUpdated &&
        !value.composing &&
        !rebuild &&
        layoutSelection.eq(value.layoutSelection)
      ) {
        return value.dragging === dragging ? value : { ...value, dragging }
      }
      const decorations =
        rebuild || treeUpdated || value.composing
          ? Decoration.set(decorate(tr.state, from, to, path, layoutSelection), true)
          : patchDecorations(tr, value.decorations, { from, to }, path, value.layoutSelection)
      return { from, to, composing, dragging, layoutSelection, decorations }
    },
    provide: (f) => EditorView.decorations.from(f, (v) => v.decorations),
  })
  const syncViewport = ViewPlugin.fromClass(
    class {
      frame = 0
      // Wait for release to distinguish a click from a drag.
      press = (event: PointerEvent) => {
        if (
          event.button === 0 &&
          !(event.target as Element).closest('input,button,.table-widget,.code-widget')
        )
          this.view.dispatch({ effects: pointer.of(true) })
      }
      release = () => {
        if (this.view.state.field(field, false)?.dragging)
          this.view.dispatch({ effects: pointer.of(false) })
      }
      constructor(readonly view: EditorView) {
        view.contentDOM.addEventListener('pointerdown', this.press)
        window.addEventListener('pointerup', this.release)
        window.addEventListener('pointercancel', this.release)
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
        this.view.contentDOM.removeEventListener('pointerdown', this.press)
        window.removeEventListener('pointerup', this.release)
        window.removeEventListener('pointercancel', this.release)
        cancelAnimationFrame(this.frame)
      }
    },
  )
  return [
    field,
    syncViewport,
    // Both sides of a hidden delimiter have the same screen position. Dragging
    // over just the word should keep its formatting when the word is replaced.
    EditorState.transactionFilter.of((tr) => {
      const range = tr.selection?.main
      if (!range || range.empty || tr.docChanged || !tr.isUserEvent('select.pointer')) return tr
      const { decorations } = tr.startState.field(field)
      let { from, to } = range
      decorations.between(range.from, range.from, (a, b, { spec }) => {
        if (spec.opensInline) from = range.to <= a + spec.opensInline ? b : a
        if (spec.closesInline) from = b
      })
      decorations.between(range.to, range.to, (a, b, { spec }) => {
        if (spec.closesInline) to = range.from >= b - spec.closesInline ? a : b
        if (spec.opensInline) to = a
      })
      if (from >= to || (from === range.from && to === range.to)) return tr
      const selection =
        range.anchor === range.from ? { anchor: from, head: to } : { anchor: to, head: from }
      return [tr, { selection }]
    }),
    // Move across an embedded image or delete it as one unit in live mode.
    EditorView.atomicRanges.of((view) =>
      view.state.field(field).decorations.update({
        filter: (_from, _to, mark) => mark.spec.widget instanceof Picture && mark.spec.widget.embedded,
      }),
    ),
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
