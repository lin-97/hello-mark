import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import { encodeText } from './document'
import { getDraft } from './draft'

async function exportBackup() {
  const draft = await getDraft()
  const text = JSON.stringify({
    schema: 'hellomark/1',
    draft: draft ? { id: draft.id, raw: encodeText(draft.text, draft.format) } : null,
    prefs: JSON.parse(localStorage.getItem('prefs') ?? '{}'),
    recent: JSON.parse(localStorage.getItem('recent') ?? '[]'),
    stars: JSON.parse(localStorage.getItem('stars') ?? '[]'),
    automatic: localStorage.getItem('checkUpdates') !== 'off',
  })
  const path = await save({
    defaultPath: 'HelloMark-1x.json',
    filters: [{ name: 'HelloMark', extensions: ['json'] }],
  })
  if (!path) return ''
  await invoke('export_backup', { path, text })
  return draft ? '已导出草稿与设置。' : '没有发现草稿，已导出设置。'
}

document.body.style.cssText = 'font:15px/1.7 system-ui;margin:32px'
const message = document.createElement('p')
message.textContent = '请先退出 HelloMark 1.x。备份中包含明文草稿和本地文件路径，请妥善保管。'
const button = document.createElement('button')
button.textContent = '导出 1.x 数据…'
button.onclick = async () => {
  button.disabled = true
  try {
    message.textContent = await exportBackup() || '已取消导出。'
  } catch (error) {
    message.textContent = '未能导出，请选择新文件。' + String(error)
  } finally {
    button.disabled = false
  }
}
document.getElementById('root')!.append(message, button)
