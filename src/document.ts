function hasBareLF(text: string) {
  for (let i = text.indexOf('\n'); i !== -1; i = text.indexOf('\n', i + 1)) {
    if (text[i - 1] !== '\r') return true
  }
  return false
}

export function decodeText(raw: string) {
  const bom = raw.startsWith('\ufeff')
  const body = bom ? raw.slice(1) : raw
  if (!body.includes('\r')) return { text: body, format: { bom, eol: '\n', endings: null } }
  if (!body.includes('\n'))
    return { text: body.replaceAll('\r', '\n'), format: { bom, eol: '\r', endings: null } }
  const normalized = body.replaceAll('\r\n', '\n')
  const bareCR = normalized.includes('\r')
  const endings = bareCR || hasBareLF(body) ? body.match(/\r\n?|\n/g) : null
  return {
    text: bareCR ? normalized.replaceAll('\r', '\n') : normalized,
    format: { bom, eol: endings?.[0] ?? '\r\n', endings },
  }
}

export function encodeText(text: string, format: ReturnType<typeof decodeText>['format']) {
  let row = 0
  const body = format.endings
    ? text.replace(/\n/g, () => format.endings?.[row++] ?? format.eol)
    : format.eol === '\n'
      ? text
      : text.replaceAll('\n', format.eol)
  return (format.bom ? '\ufeff' : '') + body
}

export const nameOf = (path: string) => path.split(/[/\\]/).pop() || path

export type Heading = { level: number; title: string; from: number }

export type LineEdit = { from: number; before: string; after: string }
type Fence = { from: number; marker: string; bare: boolean }
type Marker = Fence | Heading

function withoutImages(text: string) {
  return text.includes('data:image/')
    ? text.replace(/!\[[^\]\n]*\]\(data:image\/(?:png|jpeg|gif|webp);base64,[a-zA-Z0-9+/=]+\)/g, '')
    : text
}

const count = (text: string) => withoutImages(text).replace(/[\s#*_`~|>\[\]]/g, '').length

// Keep heading candidates even inside a fence. Removing its opening or closing
// line can change the visibility of headings arbitrarily far away.
function scan(text: string, start: number, marks: Marker[]) {
  let chars = 0
  for (let pos = 0; pos < text.length;) {
    const newline = text.indexOf('\n', pos)
    const end = newline < 0 ? text.length : newline
    const line = text.slice(pos, end)
    const from = start + pos
    const marker = /^ {0,3}(`{3,}|~{3,})/.exec(line)?.[1]
    if (marker) marks.push({ marker, from, bare: line.trim() === marker })
    else {
      const match = /^ {0,3}(#{1,6})\s+(.+)/.exec(line)
      if (match)
        marks.push({
          level: match[1].length,
          title: withoutImages(match[2]).replace(/\s+#+\s*$/, '').replace(/[*`~]/g, ''),
          from,
        })
    }
    chars += count(line)
    pos = end + 1
  }
  return chars
}

export class DocumentIndex {
  private marks: Marker[] = []
  private chars: number
  constructor(text: string) {
    this.chars = scan(text, 0, this.marks)
  }

  // Edits refer to the same previous document, in increasing offset order.
  update(edits: LineEdit[]) {
    const marks: Marker[] = []
    let cursor = 0,
      shift = 0
    const keepUntil = (limit: number) => {
      while (cursor < this.marks.length && this.marks[cursor].from < limit) {
        const mark = this.marks[cursor++]
        marks.push(shift ? { ...mark, from: mark.from + shift } : mark)
      }
    }
    for (const { from, before, after } of edits) {
      keepUntil(from)
      const end = from + before.length
      while (cursor < this.marks.length && this.marks[cursor].from < end) cursor++
      this.chars += scan(after, from + shift, marks) - count(before)
      shift += after.length - before.length
    }
    keepUntil(Infinity)
    this.marks = marks
  }

  result() {
    const headings: Heading[] = []
    let fence = ''
    for (const mark of this.marks) {
      if ('marker' in mark) {
        if (!fence) fence = mark.marker
        else if (mark.bare && mark.marker.startsWith(fence)) fence = ''
      } else if (!fence) headings.push(mark)
    }
    return { headings, chars: this.chars }
  }
}
