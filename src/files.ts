import { invoke, isTauri } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { decodeText, encodeText, nameOf } from './document'

export const harmony = import.meta.env.MODE === 'harmony'
export const desktop = !harmony && isTauri()
export const mac = !harmony && navigator.platform.includes('Mac')
export const mod = mac ? '⌘' : 'Ctrl+'
export const markdownFile = /\.(md|markdown|mdown)$/i
const filters = [{ name: 'Markdown', extensions: ['md', 'markdown', 'mdown'] }]
const browserFiles = new Map<string, File>()

interface HarmonyFiles {
  pick(suggestedName: string, existingId: string): Promise<string>
  read(id: string): Promise<[revision: string, text: string]>
  write(id: string, text: string, expected: string): Promise<string>
}

function harmonyFiles() {
  const bridge = (window as Window & { helloMarkFiles?: HarmonyFiles }).helloMarkFiles
  if (!bridge) throw Error('未连接鸿蒙文件服务，请在 HelloMark 应用中打开')
  return bridge
}

export type Entry = { id: string; name: string; children?: Entry[] }
export type FileData = {
  id: string
  text: string
  format: ReturnType<typeof decodeText>['format']
  revision?: string
}
export const isLocal = (id: string) => desktop && !!id && !id.startsWith('new:')

export function makeDoc(id: string, text: string, revision?: string): FileData {
  return { id, revision, ...decodeText(text) }
}

export function blank() {
  return makeDoc('new:' + crypto.randomUUID() + '/未命名.md', '')
}

export async function loadFile(id: string, previous?: FileData) {
  if (harmony) {
    const [revision, text] = await harmonyFiles().read(id)
    return makeDoc(id, text, revision)
  }
  if (!desktop) {
    const file = browserFiles.get(id)
    if (!file) throw Error('请重新选择该文件')
    return makeDoc(
      id,
      new TextDecoder('utf-8', { ignoreBOM: true, fatal: true }).decode(await file.arrayBuffer()),
    )
  }
  const data = await invoke<{ text: string; revision: string } | null>('read_document', {
    path: id,
    revision: previous?.revision,
  })
  return data ? makeDoc(id, data.text, data.revision) : previous!
}

export type SearchHit = { id: string; line: number; excerpt: string }

export async function searchFolder(folder: string, query: string): Promise<SearchHit[]> {
  if (isLocal(folder)) return invoke('search_folder', { path: folder, query })
  const hits: SearchHit[] = []
  const ids = [...browserFiles.keys()].filter((id) => id.startsWith(folder + '/'))
  const needle = query.toLowerCase()
  for (const id of ids) {
    const { text } = await loadFile(id)
    for (const [i, line] of text.split('\n').entries()) {
      const pos = line.toLowerCase().indexOf(needle)
      if (pos < 0) continue
      const start = Math.max(0, pos - 32)
      hits.push({ id, line: i + 1, excerpt: line.slice(start, start + 140) })
      if (hits.length === 100) return hits
    }
  }
  return hits
}

export async function listFolder(path: string): Promise<Entry[]> {
  if (!desktop) {
    const entries: Entry[] = []
    for (const id of browserFiles.keys()) {
      if (!id.startsWith(path + '/')) continue
      const parts = id.slice(path.length + 1).split('/')
      let level = entries
      let prefix = path
      for (const name of parts.slice(0, -1)) {
        prefix += '/' + name
        let dir = level.find((node) => node.id === prefix)
        if (!dir) {
          dir = { id: prefix, name, children: [] }
          level.push(dir)
        }
        level = dir.children!
      }
      level.push({ id, name: nameOf(id) })
    }
    return entries
  }
  const items = await invoke<Array<{ id: string; name: string; directory: boolean }>>('list_folder', {
    path,
  })
  return items.map(({ id, name, directory }) => ({ id, name, children: directory ? [] : undefined }))
}

export async function choose(directory = false): Promise<string | null> {
  if (harmony) return directory ? null : (await harmonyFiles().pick('', '')) || null
  if (desktop)
    return open({ directory, recursive: directory, filters: directory ? [] : filters, multiple: false })
  return new Promise((resolve) => {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = '.md,.markdown,.mdown'
    input.webkitdirectory = directory
    input.oncancel = () => resolve(null)
    input.onchange = () => {
      let result = null
      for (const file of input.files ?? []) {
        if (!markdownFile.test(file.name)) continue
        const id = 'browser:/' + (file.webkitRelativePath || file.name)
        browserFiles.set(id, file)
        result = directory ? id.split('/').slice(0, 2).join('/') : id
      }
      resolve(result)
    }
    input.click()
  })
}

export function download(name: string, text: string, type = 'text/markdown') {
  const link = document.createElement('a')
  link.href = URL.createObjectURL(new Blob([text], { type }))
  link.download = name
  link.click()
  setTimeout(() => URL.revokeObjectURL(link.href), 1000)
}

export async function imageSource(id: string, image: File): Promise<string> {
  if (!/^image\/(png|jpeg|gif|webp)$/.test(image.type)) throw Error('仅支持 PNG、JPEG、GIF 和 WebP 图片')
  if (isLocal(id)) {
    return invoke<string>('save_image', {
      document: id,
      bytes: Array.from(new Uint8Array(await image.arrayBuffer())),
      extension: image.type.slice(6).replace('jpeg', 'jpg'),
    })
  }
  // New notes and single-file pickers have no writable sibling directory.
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(reader.result as string)
    reader.onerror = () => reject(reader.error)
    reader.readAsDataURL(image)
  })
}

export async function writeFile(file: FileData, content: string, saveAs: boolean, folder: string) {
  const text = encodeText(content, file.format)
  if (harmony) {
    const bridge = harmonyFiles()
    // Picker grants are session-scoped. A restored draft needs a fresh destination.
    const id = await bridge.pick(nameOf(file.id), saveAs ? '' : file.id)
    if (!id) return null
    const revision = await bridge.write(id, text, id === file.id ? (file.revision ?? '') : '')
    if (revision === 'EXTERNAL_CHANGE') throw revision
    return makeDoc(id, text, revision)
  }
  if (!desktop) {
    download(nameOf(file.id), text)
    if (browserFiles.has(file.id)) browserFiles.set(file.id, new File([text], nameOf(file.id)))
    return makeDoc(file.id, text)
  }
  let path = file.id
  if (saveAs || !isLocal(file.id)) {
    const defaultPath = isLocal(file.id)
      ? file.id
      : folder
        ? folder + '/' + nameOf(file.id)
        : nameOf(file.id)
    const chosen = await save({ filters, defaultPath })
    if (!chosen) return null
    path = markdownFile.test(chosen) ? chosen : chosen + '.md'
  }
  const revision = await invoke<string>('save_document', {
    path,
    text,
    revision: path === file.id ? file.revision : null,
  })
  return makeDoc(path, text, revision)
}

export async function exportHTML(file: FileData, text: string) {
  const path = await save({
    defaultPath: nameOf(file.id).replace(markdownFile, '.html'),
    filters: [{ name: 'HTML', extensions: ['html'] }],
  })
  if (path) await invoke('export_html', { path, text })
}
