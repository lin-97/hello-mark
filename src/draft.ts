import type { FileData } from './files'

const database = new Promise<IDBDatabase>((resolve, reject) => {
  const request = indexedDB.open('hellomd', 1)
  request.onupgradeneeded = () => request.result.createObjectStore('draft')
  request.onsuccess = () => resolve(request.result)
  request.onerror = () => reject(request.error)
})

export async function setDraft(file: FileData | null) {
  const db = await database
  const tx = db.transaction('draft', 'readwrite')
  const store = tx.objectStore('draft')
  if (file) store.put(file, 'current')
  else store.delete('current')
  return new Promise<void>((resolve, reject) => {
    tx.oncomplete = () => resolve()
    tx.onabort = () => reject(tx.error)
  })
}

export async function getDraft(): Promise<FileData | undefined> {
  const db = await database
  const request = db.transaction('draft').objectStore('draft').get('current')
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result)
    request.onerror = () => reject(request.error)
  })
}
