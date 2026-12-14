export function splitRow(row: string) {
  const cells: string[] = []
  let start = 0
  for (let i = 0; i < row.length; i++) {
    if (row[i] === '\\') i++
    else if (row[i] === '|') {
      if (start || row.slice(start, i).trim()) cells.push(row.slice(start, i).trim())
      start = i + 1
    }
  }
  if (row.slice(start).trim()) cells.push(row.slice(start).trim())
  return cells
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
