import { EditorView, WidgetType } from '@codemirror/view'
import { redo, undo } from '@codemirror/commands'
import { Table, type MarkdownConfig } from '@lezer/markdown'
import { editCell, escapeCell, parseTable, writeTable } from './table'
import { enter } from './widgets'

const maxInlineRows = 80

// Keep GFM's delimiter detection and the full block range. The live grid
// reads cell text directly, so large tables need no offscreen inline trees.
const gfmTable = Table.parseBlock!.find((block) => block.name === 'Table')!
export const liveTables: MarkdownConfig = {
  parseBlock: [
    {
      name: 'Table',
      leaf(cx, leaf) {
        const parser = gfmTable.leaf!(cx, leaf)
        if (!parser || cx.parentType().name !== 'Document' || leaf.start !== cx.lineStart) return parser
        const next = parser.nextLine.bind(parser)
        let lines = 0
        // The first call reads the separator, followed by the data rows.
        parser.nextLine = (cx, line, leaf) => ++lines <= maxInlineRows + 1 && next(cx, line, leaf)
        return parser
      },
    },
  ],
}

function addResizeHandle(header: HTMLElement, table: HTMLTableElement) {
  const handle = header.appendChild(document.createElement('span'))
  handle.className = 'resize-column'
  handle.title = '拖动调整列宽'
  handle.onpointerdown = (event) => {
    event.preventDefault()
    handle.setPointerCapture(event.pointerId)
    const start = event.clientX,
      width = header.offsetWidth,
      total = table.offsetWidth
    for (const cell of table.rows[0].cells) cell.style.width = cell.offsetWidth + 'px'
    table.style.tableLayout = 'fixed'
    handle.onpointermove = (move) => {
      const next = Math.max(84, width + move.clientX - start)
      header.style.width = next + 'px'
      table.style.width = total + next - width + 'px'
    }
    handle.onlostpointercapture = () => {
      handle.onpointermove = null
    }
  }
}

// Structural edits replace the widget. The new widget knows how to reveal
// a target cell even if it is outside the initial scroll window.
const focusCell = new WeakMap<Element, (row: number, col: number) => void>()

export class TableBlock extends WidgetType {
  constructor(readonly source: string) {
    super()
  }
  eq(w: TableBlock) {
    return this.source === w.source
  }

  // A cell edit already lives in the focused input. Keep it and the IME selection.
  updateDOM(dom: HTMLElement) {
    return dom.hasAttribute('data-typing')
  }

  toDOM(view: EditorView) {
    const root = document.createElement('div')
    root.className = 'table-widget'
    const scroll = root.appendChild(document.createElement('div'))
    scroll.className = 'table-scroll'
    const table = scroll.appendChild(document.createElement('table'))
    const rows = parseTable(this.source)
    const lineCount = rows.length
    const windowed = lineCount > maxInlineRows + 2
    const bar = root.appendChild(document.createElement('div'))
    bar.className = 'table-tools'
    const menu = root.appendChild(document.createElement('div'))
    menu.className = 'table-menu'
    menu.hidden = true
    let row = 0,
      col = 0
    const from = () => view.posAtDOM(root)
    function update(nextRow = row, nextCol = col) {
      const start = from()
      const doc = view.state.doc
      const end = doc.line(doc.lineAt(start).number + lineCount - 1).to
      view.dispatch({
        changes: { from: start, to: end, insert: writeTable(rows) },
        userEvent: 'input.table',
      })
      const next = Array.from(view.contentDOM.querySelectorAll('.table-widget')).find(
        (el) => view.posAtDOM(el) === start,
      )
      const focusRow = Math.min(nextRow, rows.length - 1)
      if (next) focusCell.get(next)?.(focusRow, Math.min(nextCol, rows[0].length - 1))
    }
    function insertRow(at: number, focus = col) {
      rows.splice(
        at,
        0,
        rows[0].map(() => ''),
      )
      update(at, focus)
    }
    function insertColumn(at: number) {
      rows.forEach((values, r) => values.splice(at, 0, r === 1 ? '---' : ''))
      update(row, at)
    }
    function align(marker: string) {
      rows[1][col] = marker
      update()
    }
    function button(parent: HTMLElement, name: string, run: () => void, label = name) {
      const button = parent.appendChild(document.createElement('button'))
      button.textContent = label
      button.title = name
      button.setAttribute('aria-label', name)
      button.onmousedown = (e) => e.preventDefault()
      button.onclick = () => {
        menu.hidden = true
        run()
      }
      return button
    }
    const addRow = () => insertRow(Math.max(2, row + 1))
    const addColumn = () => insertColumn(col + 1)
    button(bar, '加行', addRow, '＋ 行')
    button(bar, '加列', addColumn, '＋ 列')
    button(bar, '源码', () => enter(view, from() + 1))
    button(menu, '在上方插入行', () => insertRow(Math.max(row, 2)))
    button(menu, '在下方插入行', addRow)
    button(menu, '在左侧插入列', () => insertColumn(col))
    button(menu, '在右侧插入列', addColumn)
    button(menu, '左对齐', () => align(':---'))
    button(menu, '居中对齐', () => align(':---:'))
    button(menu, '右对齐', () => align('---:'))
    const delRow = button(menu, '删行', () => {
      rows.splice(row, 1)
      update()
    })
    const delColumn = button(menu, '删列', () => {
      rows.forEach((values) => values.splice(col, 1))
      update()
    })
    delColumn.disabled = rows[0].length <= 1
    root.addEventListener('focusout', (event) => {
      if (!root.contains(event.relatedTarget as Node | null)) menu.hidden = true
    })
    root.onpointerdown = (e) => {
      if (!menu.contains(e.target as Node)) menu.hidden = true
    }
    function showMenu(x: number, y: number) {
      delRow.disabled = row === 0
      const rect = root.getBoundingClientRect()
      const bounds = view.scrollDOM.getBoundingClientRect()
      menu.hidden = false
      menu.style.left = Math.max(0, Math.min(x - rect.left, rect.width - menu.offsetWidth)) + 'px'
      menu.style.top =
        Math.max(bounds.top + 4, Math.min(y, bounds.bottom - menu.offsetHeight - 4)) - rect.top + 'px'
    }
    button(
      bar,
      '表格操作',
      () => {
        const rect = bar.getBoundingClientRect()
        showMenu(rect.right, rect.bottom)
      },
      '•••',
    )
    button(root, '末尾添加行', () => insertRow(rows.length, 0), '＋').className = 'append-row'
    button(root, '末尾添加列', () => insertColumn(rows[0].length), '＋').className = 'append-column'

    function mountRow(r: number, position: number) {
      const values = rows[r]
      const tr = table.insertRow(position)
      tr.dataset.row = String(r)
      tr.setAttribute('aria-rowindex', String(r || 1))
      for (const c of values.keys()) {
        const cell = tr.appendChild(document.createElement(r === 0 ? 'th' : 'td'))
        const alignment = rows[1][c]
        cell.style.textAlign = alignment.endsWith(':')
          ? alignment.startsWith(':')
            ? 'center'
            : 'right'
          : 'left'
        const label = '表格第' + (r ? r - 1 : 0) + '行第' + (c + 1) + '列'
        const valueText = () => values[c].replace(/\\\|/g, '|')
        const display = windowed ? cell.appendChild(document.createElement('span')) : null
        if (!r) addResizeHandle(cell, table)
        if (display) {
          display.className = 'cell-text'
          display.textContent = valueText()
          cell.setAttribute('aria-colindex', String(c + 1))
          cell.setAttribute('aria-label', label)
          cell.tabIndex = -1
          cell.onfocus = () => edit().focus()
          cell.oncontextmenu = (event) => {
            event.preventDefault()
            cell.focus()
            showMenu(event.clientX, event.clientY)
          }
        } else edit()

        function edit() {
          const input = cell.appendChild(document.createElement('input'))
          input.value = valueText()
          input.setAttribute('aria-label', label)
          if (display) {
            display.hidden = true
            input.onblur = () => {
              display.textContent = valueText()
              display.hidden = false
              input.remove()
            }
          }
          input.onfocus = () => {
            row = r
            col = c
          }
          input.oncontextmenu = (e) => {
            e.preventDefault()
            e.stopPropagation()
            input.focus()
            showMenu(e.clientX, e.clientY)
          }
          const commit = () => {
            const value = escapeCell(input.value)
            if (value === values[c]) return
            values[c] = value
            const doc = view.state.doc
            const line = doc.line(doc.lineAt(from()).number + r)
            const change = editCell(line.text, c, values)
            root.setAttribute('data-typing', '')
            view.dispatch({
              changes: {
                from: line.from + change.from,
                to: line.from + change.to,
                insert: change.insert,
              },
              userEvent: 'input.type',
            })
            root.removeAttribute('data-typing')
          }
          input.oninput = (e) => {
            if (!(e as InputEvent).isComposing) commit()
          }
          input.addEventListener('compositionend', commit)
          input.onkeydown = (event) => {
            if (event.isComposing) return
            if (event.key === 'Escape') {
              event.preventDefault()
              if (!menu.hidden) menu.hidden = true
              else enter(view, from())
            }
            const mod = event.metaKey || event.ctrlKey
            if (mod && event.key === 'Enter') {
              event.preventDefault()
              insertRow(Math.max(2, r + (event.shiftKey ? 0 : 1)))
              return
            }
            if (event.key === 'Enter' || event.key === 'Tab') {
              event.preventDefault()
              const width = values.length
              const step = (event.key === 'Tab' ? 1 : width) * (event.shiftKey ? -1 : 1)
              const next = (r ? r - 1 : 0) * width + c + step
              if (next < 0) enter(view, from())
              else if (next >= (lineCount - 1) * width) insertRow(rows.length, next % width)
              else focus(next < width ? 0 : Math.floor(next / width) + 1, next % width)
            }
            if (mod && event.key.toLowerCase() === 'z') {
              event.preventDefault()
              if (event.shiftKey) redo(view)
              else undo(view)
            }
          }
          return input
        }
      }
      return tr
    }

    const header = mountRow(0, 0)
    function focus(r: number, c: number) {
      if (windowed && r) {
        const height = header.getBoundingClientRect().height
        const top = (r - 2) * height
        if (top < scroll.scrollTop || top + 2 * height > scroll.scrollTop + scroll.clientHeight) {
          scroll.scrollTop = Math.max(0, top - scroll.clientHeight / 2)
          renderRows()
        }
      }
      const cell = table.querySelector<HTMLTableRowElement>('tr[data-row="' + r + '"]')!.cells[c]
      ;(cell.querySelector('input') ?? cell).focus()
    }
    focusCell.set(root, focus)
    // All data rows have the same height. Preserve the active row in place
    // (including its native selection and IME) across scroll window changes.
    let start = -1
    function renderRows() {
      const height = header.getBoundingClientRect().height
      const first = height ? Math.max(2, Math.floor(scroll.scrollTop / height) - 3) : 2
      if (first === start) return
      start = first
      const end = Math.min(first + 28, lineCount)
      const keep = root.contains(document.activeElement) ? row : 0
      for (const tr of Array.from(table.rows)) {
        const index = Number(tr.dataset.row)
        if (tr !== header && index !== keep && !(index >= first && index < end)) tr.remove()
      }
      let position = 1
      let last = 1
      function gap(count: number) {
        if (!count) return
        const spacer = table.insertRow(position++)
        spacer.setAttribute('aria-hidden', 'true')
        spacer.style.height = count * 2.6 + 'em'
      }
      function show(index: number) {
        gap(index - last - 1)
        if (Number(table.rows[position]?.dataset.row) !== index) mountRow(index, position)
        position++
        last = index
      }
      if (keep && keep < first) show(keep)
      for (let i = first; i < end; i++) show(i)
      if (keep >= end) show(keep)
      gap(lineCount - last - 1)
    }
    if (windowed) {
      root.classList.add('windowed')
      table.setAttribute('aria-rowcount', String(lineCount - 1))
      table.style.minWidth = rows[0].length * 84 + 'px'
      renderRows()
      scroll.onscroll = renderRows
    } else {
      for (let r = 2; r < lineCount; r++) mountRow(r, -1)
    }
    return root
  }
}
