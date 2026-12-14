import { fileIo as fs, fileUri, picker } from '@kit.CoreFileKit'
import { util } from '@kit.ArkTS'

function revision(stat: fs.Stat): string {
  return String(stat.mtimeNs) + '/' + stat.size
}

// Only the system picker can add files. The page never supplies a filesystem path.
export class DocumentBridge {
  private grants: Map<string, string> = new Map()

  async pick(suggestedName: string, existingId: string): Promise<string> {
    if (this.grants.has(existingId)) return existingId
    const dialog = new picker.DocumentViewPicker()
    let selected: string[]
    if (suggestedName) {
      const save = new picker.DocumentSaveOptions()
      save.newFileNames = [suggestedName]
      save.fileSuffixChoices = ['Markdown|.md', 'Markdown|.markdown', 'Markdown|.mdown']
      selected = await dialog.save(save)
    } else {
      const open = new picker.DocumentSelectOptions()
      open.maxSelectNumber = 1
      open.fileSuffixFilters = ['Markdown|.md,.markdown,.mdown']
      selected = await dialog.select(open)
    }
    if (!selected.length) return ''
    const uri = selected[0]
    const name = new fileUri.FileUri(uri).name
    if (!/\.(md|markdown|mdown)$/i.test(name)) throw new Error('请选择 Markdown 文件')
    const id = 'harmony:' + decodeURIComponent(uri.substring(0, uri.lastIndexOf('/') + 1)) + name
    this.grants.set(id, uri)
    return id
  }

  private uri(id: string): string {
    const uri = this.grants.get(id)
    if (!uri) throw new Error('请重新选择该文件')
    return uri
  }

  async read(id: string): Promise<string[]> {
    const file = await fs.open(this.uri(id), fs.OpenMode.READ_ONLY)
    try {
      const stat = await fs.stat(file.fd)
      const bytes = new ArrayBuffer(stat.size)
      if (stat.size && await fs.read(file.fd, bytes) !== stat.size) throw new Error('文件读取不完整')
      const decoder = util.TextDecoder.create('utf-8', { fatal: true, ignoreBOM: true })
      return [revision(stat), decoder.decodeToString(new Uint8Array(bytes))]
    } finally {
      await fs.close(file)
    }
  }

  async write(id: string, text: string, expected: string): Promise<string> {
    const file = await fs.open(this.uri(id), fs.OpenMode.READ_WRITE)
    try {
      const stat = await fs.stat(file.fd)
      if (expected && revision(stat) !== expected) return 'EXTERNAL_CHANGE'
      const bytes = util.TextEncoder.create('utf-8').encodeInto(text)
      if (bytes.length && await fs.write(file.fd, bytes.buffer) !== bytes.length) {
        throw new Error('文件写入不完整')
      }
      if (stat.size > bytes.length) await fs.truncate(file.fd, bytes.length)
      await fs.fsync(file.fd)
      return revision(await fs.stat(file.fd))
    } finally {
      await fs.close(file)
    }
  }
}
