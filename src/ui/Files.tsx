import { useEffect, useRef, useState } from 'react'
import { Tree, type NodeRendererProps } from 'react-arborist'
import { ChevronRight, ChevronDown, FileText, Folder, Search, Star } from 'lucide-react'
import { desktop, listFolder, type Entry } from '../files'
import { nameOf } from '../document'
import { Modal } from './Controls'
import { ContextMenu } from './Context'
import { fileActions, type Operation } from './FileAction'

function updateBranch(entries: Entry[], id: string, children: Entry[]): Entry[] {
  return entries.map((entry) =>
    entry.id === id
      ? { ...entry, children }
      : entry.children && (id.startsWith(entry.id + '/') || id.startsWith(entry.id + '\\'))
        ? { ...entry, children: updateBranch(entry.children, id, children) }
        : entry,
  )
}

export function flatten(entries: Entry[]): string[] {
  return entries.flatMap((entry) => (entry.children ? flatten(entry.children) : [entry.id]))
}

export function Files({
  folder,
  entries,
  setEntries,
  current,
  open,
  report,
  manage,
}: {
  folder: string
  entries: Entry[]
  setEntries: React.Dispatch<React.SetStateAction<Entry[]>>
  current: string
  open: (id: string) => void
  report: (e: unknown) => void
  manage: (op: Operation) => void
}) {
  const container = useRef<HTMLDivElement>(null)
  const [height, setHeight] = useState(300)
  useEffect(() => {
    const observer = new ResizeObserver(([size]) => setHeight(size.contentRect.height))
    observer.observe(container.current!)
    return () => observer.disconnect()
  }, [])
  return (
    <div className="files" ref={container}>
      <Tree<Entry>
        key={folder}
        data={entries}
        width="100%"
        height={height}
        indent={18}
        rowHeight={32}
        disableDrag
        disableDrop
        disableEdit
        disableMultiSelection
        openByDefault={false}
        aria-label="文件树"
        onToggle={(id) => {
          if (!desktop) return
          listFolder(id)
            .then((children) => setEntries((items) => updateBranch(items, id, children)))
            .catch(report)
        }}
        onActivate={(node) => (node.isLeaf ? open(node.id) : node.toggle())}
      >
        {({ node, style }: NodeRendererProps<Entry>) => (
          <ContextMenu items={desktop && folder ? fileActions(node.data, manage) : []}>
            <div
              className={
                'file-row' +
                (node.id === current ? ' selected' : '') +
                (node.isFocused ? ' focused' : '')
              }
              style={style}
              title={node.data.name}
              onClick={(e) => {
                e.stopPropagation()
                node.select()
                node.activate()
              }}
            >
              {node.isLeaf ? (
                <>
                  <span className="indent" />
                  <FileText />
                </>
              ) : (
                <>
                  {node.isOpen ? <ChevronDown className="chev" /> : <ChevronRight className="chev" />}
                  <Folder />
                </>
              )}
              <span className="ellipsis">{node.data.name}</span>
            </div>
          </ContextMenu>
        )}
      </Tree>
    </div>
  )
}

export type FinderMode = '快速打开' | '最近打开' | '收藏'
export function Finder({
  title,
  files,
  stars,
  toggle,
  select,
  close,
}: {
  title: FinderMode
  files: string[]
  stars: string[]
  toggle: (id: string) => void
  select: (id: string) => void
  close: () => void
}) {
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)
  const paths = files.filter((id) => id.toLowerCase().includes(query.toLowerCase())).slice(0, 100)
  return (
    <Modal title={title} onClose={close}>
      <label className="quick-input">
        <Search />
        <input
          autoFocus
          placeholder="搜索文件名或路径"
          value={query}
          onChange={(e) => {
            setQuery(e.target.value)
            setActive(0)
          }}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && paths[active]) select(paths[active])
            if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
              e.preventDefault()
              const index = Math.max(
                0,
                Math.min(active + (e.key === 'ArrowDown' ? 1 : -1), paths.length - 1),
              )
              setActive(index)
              document.getElementById('result-' + index)?.scrollIntoView({ block: 'nearest' })
            }
          }}
        />
      </label>
      <div className="results">
        {!paths.length && (
          <p className="empty">
            {title === '收藏' && !query ? '从文档右上角的更多菜单添加收藏' : '没有找到文件'}
          </p>
        )}
        {paths.map((id, i) => (
          <div
            id={'result-' + i}
            className={'result' + (i === active ? ' active' : '')}
            key={id}
            onMouseMove={() => setActive(i)}
          >
            <button onClick={() => select(id)}>
              <FileText />
              <span className="ellipsis">
                {nameOf(id)}
                <small>{id.replace('browser:/', '')}</small>
              </span>
            </button>
            <button
              className="icon-button"
              aria-label={stars.includes(id) ? '取消收藏' : '添加收藏'}
              onClick={() => toggle(id)}
            >
              <Star fill={stars.includes(id) ? 'currentColor' : 'none'} />
            </button>
          </div>
        ))}
      </div>
    </Modal>
  )
}
