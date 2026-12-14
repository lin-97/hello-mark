import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import { ChevronDown, ChevronRight, Search } from 'lucide-react'
import { nameOf, type Heading } from '../document'
import { searchFolder, type SearchHit } from '../files'
import { Modal } from './Controls'

function useResults<T>(rows: T[], select: (row: T) => void) {
  const [index, setIndex] = useState(0)
  const list = useRef<HTMLDivElement>(null)
  function navigate(e: KeyboardEvent<HTMLInputElement>) {
    if (e.nativeEvent.isComposing) return
    if (e.key === 'Enter') {
      e.preventDefault()
      if (rows[index]) select(rows[index])
    }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      setIndex(Math.max(0, Math.min(rows.length - 1, index + (e.key === 'ArrowDown' ? 1 : -1))))
    }
  }
  return { index, setIndex, list, navigate }
}

export function findSection(titles: Heading[], at: number) {
  let lo = 0,
    hi = titles.length
  while (lo < hi) {
    const mid = (lo + hi) >>> 1
    if (titles[mid].from <= at) lo = mid + 1
    else hi = mid
  }
  return Math.max(0, lo - 1)
}

const rowHeight = 32

// A heading may move as text above it changes. Use its level, label and
// occurrence among branches with the same label, independent of text offsets.
function branches(titles: Heading[]) {
  const ids = new Map<number, string>()
  const seen = new Map<string, number>()
  for (let i = 0; i < titles.length - 1; i++) {
    const h = titles[i]
    if (titles[i + 1].level <= h.level) continue
    const label = h.level + ' ' + h.title
    const n = (seen.get(label) ?? 0) + 1
    seen.set(label, n)
    ids.set(h.from, n + ' ' + label)
  }
  return ids
}

export function Outline({
  titles,
  active,
  select,
  close,
}: {
  titles: Heading[]
  active?: number
  select: (h: Heading) => void
  close?: () => void
}) {
  const [query, setQuery] = useState('')
  const panel = useRef<HTMLElement>(null)
  const [folded, setFolded] = useState(new Set<string>())
  const floating = Boolean(close)
  const groups = useMemo(() => (floating ? null : branches(titles)), [floating, titles])
  const rows = useMemo(() => {
    const needle = query.trim().toLowerCase()
    if (needle) return titles.filter((h) => h.title.toLowerCase().includes(needle))
    if (!folded.size || !groups) return titles
    let hiddenBelow = Infinity
    return titles.filter((h) => {
      if (h.level > hiddenBelow) return false
      const id = groups.get(h.from)
      hiddenBelow = id && folded.has(id) ? h.level : Infinity
      return true
    })
  }, [query, folded, titles, groups])
  const { index, setIndex, list, navigate } = useResults(rows, select)
  function toggle(id: string) {
    const next = new Set(folded)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    setFolded(next)
  }
  const [top, setTop] = useState(0)
  const [height, setHeight] = useState(0)
  // A collapsed parent represents the active section inside it.
  const current =
    active === undefined
      ? index
      : rows === titles
        ? active
        : findSection(rows, titles[active]?.from ?? 0)
  const start = Math.max(0, Math.floor(top / rowHeight) - 5)
  const end = Math.min(rows.length, Math.ceil((top + height) / rowHeight) + 5)
  useLayoutEffect(() => {
    const observer = new ResizeObserver(([size]) => setHeight(size.contentRect.height))
    observer.observe(list.current!)
    return () => observer.disconnect()
  }, [list])
  useLayoutEffect(() => {
    const el = list.current!
    const y = current * rowHeight
    if (y < el.scrollTop) el.scrollTop = y
    else if (y + rowHeight > el.scrollTop + el.clientHeight)
      el.scrollTop = y + rowHeight - el.clientHeight
    setTop(el.scrollTop)
  }, [list, current, query, rows.length])
  useEffect(() => {
    if (!close) return
    const dismiss = (e: PointerEvent) => {
      const node = e.target as Element
      if (!panel.current?.contains(node) && !node.closest('[aria-label="文档大纲"]')) close()
    }
    document.addEventListener('pointerdown', dismiss)
    return () => document.removeEventListener('pointerdown', dismiss)
  }, [close])
  return (
    <aside ref={panel} className={close ? 'outline floating' : 'outline'}>
      {close ? (
        <label className="quick-input">
          <Search />
          <input
            autoFocus
            placeholder="定位标题"
            value={query}
            onKeyDown={navigate}
            onChange={(e) => {
              setQuery(e.target.value)
              setIndex(0)
            }}
          />
        </label>
      ) : (
        <div className="outline-title">文档大纲</div>
      )}
      <div ref={list} className="outline-items" onScroll={(e) => setTop(e.currentTarget.scrollTop)}>
        <div
          style={{
            height: rows.length * rowHeight,
            paddingTop: Math.min(start, rows.length) * rowHeight,
          }}
        >
          {rows.slice(start, end).map((h, i) => {
            const branch = groups?.get(h.from)
            const collapsed = !!branch && folded.has(branch)
            const indent = 18 + Math.max(0, h.level - (close ? 1 : 2)) * 12
            return (
              <div key={h.from} className="heading-row" style={{ height: rowHeight }}>
                <button
                  className={'heading-link ellipsis' + (current === start + i ? ' current' : '')}
                  title={h.title}
                  style={{ paddingLeft: indent + (groups?.size ? 6 : 0) }}
                  onClick={() => select(h)}
                >
                  {h.title}
                </button>
                {branch && (
                  <button
                    className="fold-heading"
                    style={{ left: indent - 16 }}
                    aria-label={(collapsed ? '展开' : '折叠') + h.title}
                    aria-expanded={!collapsed}
                    onClick={() => toggle(branch)}
                  >
                    {collapsed ? <ChevronRight /> : <ChevronDown />}
                  </button>
                )}
              </div>
            )
          })}
        </div>
        {!rows.length && <p className="empty">{query ? '未找到标题' : '暂无标题'}</p>}
      </div>
    </aside>
  )
}

function Excerpt({ text, query }: { text: string; query: string }) {
  const needle = query.trim()
  const start = text.toLowerCase().indexOf(needle.toLowerCase())
  if (start < 0) return <>{text}</>
  const end = start + needle.length
  return (
    <>
      {text.slice(0, start)}
      <mark>{text.slice(start, end)}</mark>
      {text.slice(end)}
    </>
  )
}

export function WorkspaceSearch({
  folder,
  close,
  select,
}: {
  folder: string
  close: () => void
  select: (hit: SearchHit, query: string) => void
}) {
  const [query, setQuery] = useState('')
  const [hits, setHits] = useState<SearchHit[]>([])
  const [message, setMessage] = useState('')
  const open = (hit: SearchHit) => select(hit, query.trim())
  const { index, setIndex, list, navigate } = useResults(hits, open)
  useEffect(() => {
    list.current?.children[index]?.scrollIntoView({ block: 'nearest' })
  }, [index, list])
  useEffect(() => {
    const text = query.trim()
    if (!text) return
    const controller = new AbortController()
    const timer = window.setTimeout(() => {
      searchFolder(folder, text, controller.signal).then(
        (results) => {
          if (controller.signal.aborted) return
          setHits(results)
          setMessage(
            results.length === 100 ? '显示前 100 条匹配' : results.length ? '' : '未找到匹配内容',
          )
        },
        (error) => {
          if (!controller.signal.aborted) setMessage(String(error))
        },
      )
    }, 200)
    return () => {
      controller.abort()
      clearTimeout(timer)
    }
  }, [query, folder])
  return (
    <Modal title="工作区全文搜索" onClose={close} wide>
      <label className="quick-input">
        <Search />
        <input
          autoFocus
          placeholder="搜索 Markdown 正文"
          value={query}
          onKeyDown={navigate}
          onChange={(e) => {
            setQuery(e.target.value)
            setIndex(0)
            setHits([])
            setMessage(e.target.value.trim() ? '搜索中…' : '')
          }}
        />
      </label>
      <div className="results search-hits" ref={list}>
        {hits.map((hit, i) => (
          <div key={hit.id + '#' + hit.line} className={'result' + (i === index ? ' active' : '')}>
            <button onClick={() => open(hit)}>
              <span className="ellipsis">
                <span className="hit-location">
                  <strong>{nameOf(hit.id)}</strong>
                  <span className="ellipsis" title={hit.id}>
                    {hit.id.slice(folder.length + 1, -nameOf(hit.id).length).replace(/[\\/]$/, '')}
                  </span>
                  <span>第 {hit.line} 行</span>
                </span>
                <small>
                  <Excerpt text={hit.excerpt} query={query} />
                </small>
              </span>
            </button>
          </div>
        ))}
      </div>
      {message && <p className="search-message">{message}</p>}
    </Modal>
  )
}
