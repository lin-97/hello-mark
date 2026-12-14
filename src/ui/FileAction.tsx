import { useState } from 'react'
import { Modal, type Action } from './Controls'
import type { Entry } from '../files'
import { nameOf } from '../document'

const names = {
  newFile: '新建文件',
  newFolder: '新建文件夹',
  rename: '重命名',
  move: '移动到…',
  trash: '移到废纸篓',
}
export type Operation = { action: keyof typeof names; path: string }
export function fileActions(entry: Entry, run: (op: Operation) => void, root = false): Action[] {
  const items: (keyof typeof names)[] = []
  if (entry.children) items.push('newFile', 'newFolder')
  if (!root) items.push('rename', 'move', 'trash')
  return items.map((action) => ({ name: names[action], run: () => run({ action, path: entry.id }) }))
}
export function FileAction({
  op,
  close,
  submit,
}: {
  op: Operation
  close: () => void
  submit: (name: string) => Promise<void>
}) {
  const title = names[op.action]
  const [name, setName] = useState(op.action === 'rename' ? nameOf(op.path) : '')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const trash = op.action === 'trash'
  return (
    <Modal title={title} onClose={close}>
      <form
        onSubmit={(e) => {
          e.preventDefault()
          setBusy(true)
          submit(name.trim()).catch((e) => {
            setError(String(e))
            setBusy(false)
          })
        }}
      >
        {trash ? (
          <p>将“{nameOf(op.path)}”及其中的内容移到系统废纸篓？</p>
        ) : (
          <input
            className="file-name"
            value={name}
            autoFocus
            onFocus={(e) => e.target.select()}
            aria-label="名称"
            placeholder="输入名称"
            onChange={(e) => setName(e.target.value)}
          />
        )}
        {error && <p role="alert">{error}</p>}
        <div className="modal-actions">
          <button type="button" onClick={close}>
            取消
          </button>
          <button className="primary" type="submit" disabled={busy || (!trash && !name.trim())}>
            {trash ? title : '确定'}
          </button>
        </div>
      </form>
    </Modal>
  )
}
