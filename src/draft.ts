import { ChangeSet, Text } from '@codemirror/state'
import type { FileData } from './files'

const database = new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open('hellomd', 1)
  request.onupgradeneeded = () => request.result.createObjectStore('draft')
  request.onsuccess = () => resolve(request.result)
  request.onerror = () => reject(request.error)
})

const largeDraft = 512 * 1024
const maxEdits = 128
let checkpoint: { file: FileData; doc: Text; edits: number } | null = null

// Keep the existing 'current' snapshot. Numeric keys hold only the changes
// since that snapshot, in application order, in the same IDB transaction.
export async function setDraft(
  batch: {
    file: FileData
    before: Text
    doc: Text
    changes: ChangeSet
  } | null,
) {
  const db = await database
  const tx = db.transaction('draft', 'readwrite')
  const store = tx.objectStore('draft')
  if (!batch) {
    store.clear()
    checkpoint = null
  } else {
    const { file, before, doc, changes } = batch
    const append =
      doc.length >= largeDraft &&
      checkpoint?.file === file &&
      checkpoint.doc === before &&
      checkpoint.edits < maxEdits
    if (append && checkpoint) {
      store.put(changes.toJSON(), checkpoint.edits + 1)
      checkpoint = { file, doc, edits: checkpoint.edits + 1 }
    } else {
      store.clear()
      store.put({ ...file, text: doc.toString() }, 'current')
      checkpoint = { file, doc, edits: 0 }
    }
  }
  return new Promise<void>((resolve, reject) => {
    tx.oncomplete = () => resolve()
    tx.onabort = () => {
      checkpoint = null
      reject(tx.error)
    }
  })
}

export async function getDraft(): Promise<FileData | undefined> {
  const db = await database
  const store = db.transaction('draft').objectStore('draft')
  const base = store.get('current')
  const patches = store.getAll(IDBKeyRange.bound(1, maxEdits))
  await new Promise<void>((resolve, reject) => {
    store.transaction.oncomplete = () => resolve()
    store.transaction.onabort = () => reject(store.transaction.error)
  })
  const file: FileData | undefined = base.result
  if (!file || !patches.result.length) return file
  let doc = Text.of(file.text.split('\n'))
  for (const change of patches.result) doc = ChangeSet.fromJSON(change).apply(doc)
  return { ...file, text: doc.toString() }
}
