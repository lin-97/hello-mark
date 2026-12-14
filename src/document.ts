export function decodeText(raw: string) {
  const bom = raw.startsWith('\ufeff')
  const body = bom ? raw.slice(1) : raw
  const eol = body.match(/\r\n?|\n/)?.[0] ?? '\n'
  const mixed = body.replaceAll(eol, '').match(/[\n\r]/) || (eol === '\r' && body.includes('\n'))
  return {
    text: body.replace(/\r\n?/g, '\n'),
    format: { bom, eol, endings: mixed ? body.match(/\r\n?|\n/g) : null },
  }
}

export function encodeText(text: string, format: ReturnType<typeof decodeText>['format']) {
  let row = 0
  const body = format.endings
    ? text.replace(/\n/g, () => format.endings?.[row++] ?? format.eol)
    : text.replaceAll('\n', format.eol)
  return (format.bom ? '\ufeff' : '') + body
}

export const nameOf = (path: string) => path.split(/[/\\]/).pop() || path

export type Heading = { level: number; title: string; from: number }
export function analyze(text: string) {
  const headings: Heading[] = []
  let fence = ''
  let offset = 0
  let chars = 0
  for (const line of text.split('\n')) {
    const marker = /^ {0,3}(`{3,}|~{3,})/.exec(line)?.[1]
    if (marker && !fence) fence = marker
    else if (marker?.startsWith(fence) && !line.trim().slice(marker.length)) fence = ''
    else if (!fence) {
      const match = /^ {0,3}(#{1,6})\s+(.+)/.exec(line)
      if (match)
        headings.push({
          level: match[1].length,
          title: match[2].replace(/\s+#+\s*$/, '').replace(/[*`~]/g, ''),
          from: offset,
        })
    }
    offset += line.length + 1
    chars += line.replace(/[\s#*_`~|>\[\]]/g, '').length
  }
  return { headings, chars }
}
