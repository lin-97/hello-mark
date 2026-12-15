import MarkdownIt from 'markdown-it'

const inline = new MarkdownIt({ html: false, linkify: false })

export function renderCell(text: string) {
  return inline.renderInline(text)
}

function cellRanges(row: string) {
  const cells: { from: number; to: number }[] = []
  function add(start: number, end: number) {
    const cell = row.slice(start, end)
    const from = end - cell.trimStart().length
    cells.push({ from, to: from + cell.trim().length })
  }
  let start = 0
  for (let i = 0; i < row.length; i++) {
    if (row[i] === '\\') i++
    else if (row[i] === '|') {
      if (start || row.slice(start, i).trim()) add(start, i)
      start = i + 1
    }
  }
  if (row.slice(start).trim()) add(start, row.length)
  return cells
}

export function splitRow(row: string) {
  return cellRanges(row).map(({ from, to }) => row.slice(from, to))
}

// Keep whitespace, optional edge pipes and every unrelated cell unchanged.
export function editCell(row: string, column: number, values: string[]) {
  const cell = cellRanges(row)[column]
  if (!cell) return { from: 0, to: row.length, insert: writeTable([values]) }
  return { ...cell, insert: values[column] }
}

export function parseTable(source: string) {
  const rows = source.split('\n').map(splitRow)
  const width = Math.max(...rows.map((row) => row.length))
  for (const row of rows) while (row.length < width) row.push('')
  return rows
}

export const writeTable = (rows: string[][]) =>
  rows.map((row) => '| ' + row.join(' | ') + ' |').join('\n')

export const escapeCell = (text: string) => text.replace(/[\r\n]+/g, ' ').replace(/\|/g, '\\|')
