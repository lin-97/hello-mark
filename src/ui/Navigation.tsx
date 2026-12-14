import { useEffect, useLayoutEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import { Search } from 'lucide-react'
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

const rowHeight = 32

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
  const rows = useMemo(
    () => (query ? titles.filter((h) => h.title.toLowerCase().includes(query.toLowerCase())) : titles),
    [query, titles],
  )
  const { index, setIndex, list, navigate } = useResults(rows, select)
  const [top, setTop] = useState(0)
  const [height, setHeight] = useState(0)
  const current = active ?? index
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
          {rows.slice(start, end).map((h, i) => (
            <button
              key={h.from}
              className={'ellipsis' + (current === start + i ? ' current' : '')}
              title={h.title}
              style={{
                height: rowHeight,
                paddingLeft: 18 + Math.max(0, h.level - (close ? 1 : 2)) * 12,
              }}
              onClick={() => select(h)}
            >
              {h.title}
            </button>
          ))}
        </div>
        {!rows.length && <p className="empty">{query ? '未找到标题' : '暂无标题'}</p>}
      </div>
    </aside>
  )
}

export function WorkspaceSearch({
  folder,
  close,
  select,
}: {
  folder: string
  close: () => void
  select: (hit: SearchHit) => void
}) {
  const [query, setQuery] = useState('')
  const [hits, setHits] = useState<SearchHit[]>([])
  const [message, setMessage] = useState('')
  const { index, setIndex, list, navigate } = useResults(hits, select)
  useEffect(() => {
    list.current?.children[index]?.scrollIntoView({ block: 'nearest' })
  }, [index, list])
  useEffect(() => {
    const text = query.trim()
    if (!text) return
    let current = true
    const timer = window.setTimeout(() => {
      searchFolder(folder, text).then(
        (results) => {
          if (!current) return
          setHits(results)
          setMessage(
            results.length === 100 ? '显示前 100 条匹配' : results.length ? '' : '未找到匹配内容',
          )
        },
        (error) => {
          if (current) setMessage(String(error))
        },
      )
    }, 200)
    return () => {
      current = false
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
      <div className="results" ref={list}>
        {hits.map((hit, i) => (
          <div key={hit.id + '#' + hit.line} className={'result' + (i === index ? ' active' : '')}>
            <button onClick={() => select(hit)}>
              <span className="ellipsis">
                {nameOf(hit.id)} · 第 {hit.line} 行
                <small title={hit.id}>
                  {hit.id.slice(folder.length + 1)}　{hit.excerpt}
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
