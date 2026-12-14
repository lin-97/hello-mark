import { parser } from '@lezer/markdown'
import type { Heading } from '../document'

export function anchorIds(headings: Heading[]) {
  const used = new Set<string>()
  const next = new Map<string, number>()
  return headings.map(({ title }) => {
    const base =
      title
        .trim()
        .toLowerCase()
        .replace(/[^\p{L}\p{N}\p{M}\s_-]/gu, '')
        .replace(/\s+/g, '-') || 'section'
    let n = next.get(base) ?? 0
    let id = n ? base + '-' + n : base
    while (used.has(id)) id = base + '-' + ++n
    next.set(base, n + 1)
    used.add(id)
    return id
  })
}

export function relativeNote(current: string, link: string) {
  const slash = current.includes('\\') ? '\\' : '/'
  const parts = current.split(slash)
  parts.pop()
  for (const item of link.split(/[/\\]/)) {
    if (!item || item === '.') continue
    if (item === '..') parts.pop()
    else parts.push(item)
  }
  return parts.join(slash)
}

// Parse on save/export only. Markdown-looking text in code stays untouched.
export function imageReferences(text: string) {
  const images: { from: number; to: number; src: string }[] = []
  if (!text.includes('![')) return images
  parser.parse(text).iterate({
    enter(ref) {
      if (ref.name !== 'Image') return
      const url = ref.node.getChild('URL')
      if (url) {
        const raw = text.slice(url.from, url.to)
        const inset = raw.startsWith('<') ? 1 : 0
        images.push({
          from: url.from + inset,
          to: url.to - inset,
          src: raw.slice(inset, raw.length - inset),
        })
      }
      return false
    },
  })
  return images
}
