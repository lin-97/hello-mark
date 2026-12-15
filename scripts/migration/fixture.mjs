// Execute from the generated helper project, with the production JS bundle.
import assert from 'node:assert/strict'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { ChangeSet } from '@codemirror/state'
import { chromium } from 'playwright'

const out = process.argv[2]
await mkdir(out, { recursive: true })
const png = await readFile('../../assets/mark.png')
const text = '# 迁移 📝\n![图片](data:image/png;base64,' + png.toString('base64') + ')\n' +
  '中文草稿 Alpha 🌏\n'.repeat(41000)
const draft = {
  text, id: 'new:sample/未命名.md',
  format: { bom: true, eol: '\n', endings: ['\r\n', '\n', '\r'] }
}
const patches = []
let expected = text
for (let i = 1; i <= 128; i++) {
  const insert = '变更 ' + i + ' 📘\n'
  patches.push(ChangeSet.of({ from: expected.length, insert }, expected.length).toJSON())
  expected += insert
}
const browser = await chromium.launch({ channel: process.env.CHROME_CHANNEL })
try {
  const page = await browser.newPage()
  await page.route('http://fixture.test/**', async route => {
    const path = new URL(route.request().url()).pathname
    if (path === '/seed') return route.fulfill({ contentType: 'text/html', body: '<html></html>' })
    if (path === '/' || path.startsWith('/assets/')) {
      return route.fulfill({ path: path === '/' ? 'dist/index.html' : 'dist' + path })
    }
    return route.abort()
  })
  await page.goto('http://fixture.test/seed')
  await page.evaluate(async ({ draft, patches }) => {
    localStorage.setItem('prefs', JSON.stringify({
      theme: 'dark', size: 19, width: 600, leading: 1.8, saveImages: false,
    }))
    localStorage.setItem('recent', JSON.stringify(['/tmp/old.md', 'guide:start']))
    localStorage.setItem('stars', JSON.stringify(['/tmp/old.md']))
    localStorage.setItem('checkUpdates', 'off')
    await new Promise((resolve, reject) => {
      const req = indexedDB.open('hellomd', 1)
      req.onupgradeneeded = () => req.result.createObjectStore('draft')
      req.onerror = () => reject(req.error)
      req.onsuccess = () => {
        const tx = req.result.transaction('draft', 'readwrite')
        const store = tx.objectStore('draft')
        store.put(draft, 'current')
        patches.forEach((edit, i) => store.put(edit, i + 1))
        tx.oncomplete = () => { req.result.close(); resolve() }
        tx.onabort = () => reject(tx.error)
      }
    })
  }, { draft, patches })
  await page.addInitScript(() => {
    window.__TAURI_INTERNALS__ = {
      invoke: async (cmd, args) => {
        if (cmd === 'plugin:dialog|save') return 'fixture.json'
        if (cmd === 'export_backup') { window.backup = args.text; return }
        throw Error(cmd)
      }
    }
  })
  await page.goto('http://fixture.test/')
  await page.getByRole('button').click()
  await page.waitForFunction(() => window.backup || document.body.textContent.includes('未能导出'))
  const json = await page.evaluate(() => window.backup)
  assert.ok(json, await page.locator('body').innerText())
  const raw = '\ufeff' + expected.replace('\n', '\r\n').replace('🌏\n', '🌏\r')
  assert.ok(JSON.parse(json).draft.raw === raw, 'export must preserve all text, BOM and mixed EOL')
  await writeFile(out + '/backup.json', json)
  await writeFile(out + '/expected.md', raw)
  console.log('PASS IndexedDB snapshot + 128 ChangeSets, Unicode, inline PNG and mixed endings')
} finally {
  await browser.close()
}
