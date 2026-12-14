import { EditorView, WidgetType } from '@codemirror/view'
import { redo, undo } from '@codemirror/commands'
import { editCell, escapeCell, parseTable, writeTable } from './table'
import { enter } from './widgets'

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
      const end = doc.line(doc.lineAt(start).number + table.rows.length).to
      view.dispatch({
        changes: { from: start, to: end, insert: writeTable(rows) },
        userEvent: 'input.table',
      })
      const next = Array.from(view.contentDOM.querySelectorAll('.table-widget')).find(
        (el) => view.posAtDOM(el) === start,
      )
      const focusRow = Math.min(nextRow, rows.length - 1)
      next
        ?.querySelector('table')
        ?.rows[focusRow ? focusRow - 1 : 0]?.cells[Math.min(nextCol, rows[0].length - 1)]?.querySelector(
          'input',
        )
        ?.focus()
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

    for (const [r, values] of rows.entries()) {
      if (r === 1) continue
      const tr = table.insertRow()
      for (const [c, value] of values.entries()) {
        const cell = tr.appendChild(document.createElement(r === 0 ? 'th' : 'td'))
        const alignment = rows[1][c]
        cell.style.textAlign = alignment.endsWith(':')
          ? alignment.startsWith(':')
            ? 'center'
            : 'right'
          : 'left'
        const input = cell.appendChild(document.createElement('input'))
        input.value = value.replace(/\\\|/g, '|')
        input.setAttribute('aria-label', '表格第' + tr.rowIndex + '行第' + (c + 1) + '列')
        if (!r) addResizeHandle(cell, table)
        input.onfocus = () => {
          row = r
          col = c
        }
        input.oncontextmenu = (e) => {
          e.preventDefault()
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
            changes: { from: line.from + change.from, to: line.from + change.to, insert: change.insert },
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
            const next = tr.rowIndex * width + c + step
            if (next < 0) enter(view, from())
            else if (next >= table.rows.length * width) insertRow(rows.length, next % width)
            else table.rows[Math.floor(next / width)].cells[next % width].querySelector('input')?.focus()
          }
          if (mod && event.key.toLowerCase() === 'z') {
            event.preventDefault()
            if (event.shiftKey) redo(view)
            else undo(view)
          }
        }
      }
    }
    return root
  }
}
