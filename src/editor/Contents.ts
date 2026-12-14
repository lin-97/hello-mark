import { EditorView, WidgetType } from '@codemirror/view'
import type { Heading } from '../document'
import { enter } from './widgets'

const data = new WeakMap<EditorView, Heading[]>()
const render = new WeakMap<Element, () => void>()
export function updateContents(view: EditorView, headings: Heading[]) {
  data.set(view, headings)
  for (const toc of view.contentDOM.querySelectorAll('.md-toc')) render.get(toc)?.()
}

export class Contents extends WidgetType {
  eq() {
    return true
  }
  toDOM(view: EditorView) {
    const box = document.createElement('div')
    box.className = 'md-toc'
    const label = box.appendChild(document.createElement('button'))
    label.textContent = '目录'
    label.title = '编辑目录标记'
    label.onclick = () => enter(view, view.posAtDOM(box) + 1)
    const list = box.appendChild(document.createElement('div'))
    const inner = list.appendChild(document.createElement('div'))
    const draw = () => {
      const rows = data.get(view) ?? []
      const start = Math.max(0, Math.floor(list.scrollTop / 30) - 2)
      inner.replaceChildren()
      inner.style.height = rows.length * 30 + 'px'
      inner.style.paddingTop = start * 30 + 'px'
      for (const row of rows.slice(start, start + 16)) {
        const item = inner.appendChild(document.createElement('button'))
        item.textContent = row.title
        item.style.paddingLeft = 10 + 14 * (row.level - 1) + 'px'
        item.onclick = () => {
          const anchor = Math.min(row.from, view.state.doc.length)
          view.dispatch({
            selection: { anchor },
            effects: EditorView.scrollIntoView(anchor, { y: 'start', yMargin: 25 }),
          })
          view.focus()
        }
      }
    }
    render.set(box, () => {
      draw()
      view.requestMeasure()
    })
    list.onscroll = draw
    draw()
    return box
  }
}
