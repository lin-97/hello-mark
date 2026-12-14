import type { Tree } from '@lezer/common'
import { highlightCode } from '@lezer/highlight'
import { codeHighlight } from './highlight'
import { EditorView, WidgetType } from '@codemirror/view'
import { redo, undo } from '@codemirror/commands'
import { invoke } from '@tauri-apps/api/core'
import { escapeCell, parseTable, writeTable } from './table'

function enter(view: EditorView, anchor: number) {
  view.dispatch({ selection: { anchor }, scrollIntoView: true })
  view.focus()
}

export class TaskBox extends WidgetType {
  constructor(
    readonly from: number,
    readonly checked: boolean,
  ) {
    super()
  }
  eq(w: TaskBox) {
    return w.checked === this.checked && w.from === this.from
  }
  toDOM(view: EditorView) {
    const box = document.createElement('input')
    box.type = 'checkbox'
    box.className = 'task-box'
    box.checked = this.checked
    box.setAttribute('aria-label', '切换任务状态')
    box.onchange = () => {
      view.dispatch({
        changes: { from: this.from + 1, to: this.from + 2, insert: box.checked ? 'x' : ' ' },
        userEvent: 'input.task',
      })
      view.focus()
    }
    return box
  }
}

export class Picture extends WidgetType {
  constructor(
    readonly from: number,
    readonly path: string,
    readonly source: string,
    readonly alt: string,
  ) {
    super()
  }
  eq(w: Picture) {
    return w.path === this.path && w.source === this.source && w.from === this.from && w.alt === this.alt
  }
  toDOM(view: EditorView) {
    const image = document.createElement('img')
    image.alt = this.alt || this.source
    image.className = 'md-picture'
    image.onclick = () => enter(view, this.from + 2)
    image.onload = () => view.requestMeasure()
    invoke<ArrayBuffer>('read_image', { document: this.path, source: this.source }).then(
      (data) => {
        if (image.isConnected) image.src = URL.createObjectURL(new Blob([data]))
      },
      () => {
        image.title = '无法读取图片，单击编辑路径'
      },
    )
    return image
  }
  destroy(image: HTMLElement) {
    URL.revokeObjectURL((image as HTMLImageElement).src)
  }
}

export class CodeBlock extends WidgetType {
  constructor(
    readonly from: number,
    readonly fence: string,
    readonly start: number,
    readonly end: number,
    readonly tree: Tree,
  ) {
    super()
  }
  eq(w: CodeBlock) {
    return w.from === this.from && w.fence === this.fence && w.tree === this.tree
  }
  toDOM(view: EditorView) {
    const block = document.createElement('div')
    block.className = 'code-widget'
    const code = block.appendChild(document.createElement('pre'))
    let pos = this.from + this.start
    const addLine = (start: number) => {
      const line = code.appendChild(document.createElement('div'))
      line.onclick = () => enter(view, start)
      return line
    }
    let row = addLine(pos)
    highlightCode(
      this.fence,
      this.tree,
      codeHighlight,
      (text, classes) => {
        if (classes) {
          const token = row.appendChild(document.createElement('span'))
          token.className = classes
          token.textContent = text
        } else row.append(text)
        pos += text.length
      },
      () => {
        row = addLine(++pos)
      },
      this.start,
      this.end,
    )
    const copy = block.appendChild(document.createElement('button'))
    copy.className = 'copy-code'
    copy.title = '复制代码'
    copy.setAttribute('aria-label', copy.title)
    copy.onclick = async () => {
      await navigator.clipboard.writeText(this.fence.slice(this.start, this.end))
      copy.classList.add('copied')
      setTimeout(() => copy.classList.remove('copied'), 1200)
    }
    return block
  }
}

export class TableBlock extends WidgetType {
  constructor(
    readonly from: number,
    readonly source: string,
  ) {
    super()
  }
  eq(w: TableBlock) {
    return this.from === w.from && this.source === w.source
  }
  updateDOM(dom: HTMLElement) {
    return dom.dataset.from === String(this.from) && dom.dataset.content === this.source
  }

  toDOM(view: EditorView) {
    const root = document.createElement('div')
    root.className = 'table-widget'
    root.dataset.from = String(this.from)
    root.dataset.content = this.source
    const rows = parseTable(this.source)
    const table = root.appendChild(document.createElement('table'))
    let row = 0,
      col = 0
    const renderChange = (typing = false) => {
      const previous = root.dataset.content!
      const insert = writeTable(rows)
      if (typing) root.dataset.content = insert
      view.dispatch({
        changes: { from: this.from, to: this.from + previous.length, insert },
        userEvent: typing ? 'input.type' : 'input.table',
      })
      view.requestMeasure()
    }
    for (const [r, values] of rows.entries()) {
      if (r === 1) continue
      const tr = table.insertRow()
      for (const [c, value] of values.entries()) {
        const cell = tr.appendChild(document.createElement(r === 0 ? 'th' : 'td'))
        const align = rows[1][c]
        cell.style.textAlign = align.endsWith(':')
          ? align.startsWith(':')
            ? 'center'
            : 'right'
          : 'left'
        const input = cell.appendChild(document.createElement('input'))
        input.value = value.replace(/\\\|/g, '|')
        input.setAttribute('aria-label', '表格第' + tr.rowIndex + '行第' + (c + 1) + '列')
        input.onfocus = () => {
          row = r
          col = c
        }
        const commit = () => {
          const value = escapeCell(input.value)
          if (value === rows[r][c]) return
          rows[r][c] = value
          renderChange(true)
        }
        input.oninput = (e) => {
          if (!(e as InputEvent).isComposing) commit()
        }
        input.addEventListener('compositionend', commit)
        input.onkeydown = (event) => {
          if (event.isComposing) return
          if (event.key === 'Escape') {
            event.preventDefault()
            enter(view, this.from)
          }
          if (event.key === 'Enter' || event.key === 'Tab') {
            event.preventDefault()
            const cells = Array.from(table.querySelectorAll('input'))
            const delta = event.key === 'Tab' ? 1 : values.length
            const next = cells.indexOf(input) + delta * (event.shiftKey ? -1 : 1)
            if (cells[next]) cells[next].focus()
            else enter(view, next < 0 ? this.from : this.from + root.dataset.content!.length)
          }
          if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'z') {
            event.preventDefault()
            if (event.shiftKey) redo(view)
            else undo(view)
          }
        }
      }
    }
    const bar = root.appendChild(document.createElement('div'))
    bar.className = 'table-tools'
    const actions: [string, () => void][] = [
      [
        '加行',
        () =>
          rows.splice(
            Math.max(2, row + 1),
            0,
            rows[0].map(() => ''),
          ),
      ],
      ['加列', () => rows.forEach((values, r) => values.splice(col + 1, 0, r === 1 ? '---' : ''))],
      [
        '删行',
        () => {
          if (row > 1) rows.splice(row, 1)
        },
      ],
      [
        '删列',
        () => {
          if (rows[0].length > 1) rows.forEach((values) => values.splice(col, 1))
        },
      ],
    ]
    for (const [title, action] of actions) {
      const button = bar.appendChild(document.createElement('button'))
      button.textContent = title
      button.onmousedown = (e) => e.preventDefault()
      button.onclick = () => {
        action()
        renderChange()
      }
    }
    const raw = bar.appendChild(document.createElement('button'))
    raw.textContent = '源码'
    raw.onclick = () => enter(view, this.from + 1)
    return root
  }
}
