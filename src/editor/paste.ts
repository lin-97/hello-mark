import Turndown from 'turndown'
const convert = new Turndown({ headingStyle: 'atx', codeBlockStyle: 'fenced', bulletListMarker: '-' })
convert.remove(['script', 'style', 'noscript', 'iframe', 'object', 'form'])
convert.addRule('table', {
  filter: 'table',
  replacement: (_, node) => {
    const rows = Array.from((node as HTMLTableElement).rows, (row) =>
      Array.from(row.cells, (cell) =>
        convert.turndown(cell.innerHTML).replace(/\n+/g, '<br>').replace(/\|/g, '\\|'),
      ),
    )
    if (!rows.length) return ''
    const cols = rows.reduce((n, row) => Math.max(n, row.length), 0)
    rows.splice(1, 0, Array(cols).fill('---'))
    return (
      '\n\n' +
      rows
        .map((row) => '| ' + Array.from({ length: cols }, (_, i) => row[i] ?? '').join(' | ') + ' |')
        .join('\n') +
      '\n\n'
    )
  },
})
export function pastedMarkdown(html: string) {
  const template = document.createElement('template')
  template.innerHTML = html
  for (const el of template.content.querySelectorAll('a,img')) {
    const attr = el.tagName === 'IMG' ? 'src' : 'href'
    const url = el.getAttribute(attr)?.trim() ?? ''
    if (/^[^/]*:/.test(url) && !/^https?:\/\//i.test(url)) el.removeAttribute(attr)
  }
  return convert.turndown(template.content)
}
