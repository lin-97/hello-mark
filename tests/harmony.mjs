// Run the packaged editor against DocumentBridge.ets with Node-backed Harmony kit stubs.
// The system picker, ArkWeb IPC and IME still need a 2in1 device.
import assert from 'node:assert/strict'
import { fstatSync, readSync, writeSync, ftruncateSync, fsyncSync } from 'node:fs'
import { mkdir, mkdtemp, open, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { basename, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { runInNewContext } from 'node:vm'
import { chromium, expect } from '@playwright/test'
import ts from 'typescript'

const source = 'harmony/entry/src/main'
const web = source + '/resources/rawfile/web'
const origin = 'https://hellomark.invalid'
const choices = []
const selections = []
class DocumentViewPicker {
  async select(options) {
    assert.equal(options.maxSelectNumber, 1)
    selections.push('open')
    return choices.shift()
  }
  async save(options) {
    assert.deepEqual(
      [...options.fileSuffixChoices],
      ['Markdown|.md', 'Markdown|.markdown', 'Markdown|.mdown'],
    )
    selections.push(options.newFileNames[0])
    const selected = choices.shift()
    if (selected.length) await (await open(new URL(selected[0]), 'a')).close()
    return selected
  }
}

const kits = {
  '@kit.CoreFileKit': {
    picker: { DocumentViewPicker, DocumentSelectOptions: class {}, DocumentSaveOptions: class {} },
    fileUri: {
      FileUri: class {
        constructor(uri) {
          this.name = basename(fileURLToPath(uri))
        }
      },
    },
    fileIo: {
      OpenMode: { READ_ONLY: 'r', READ_WRITE: 'r+' },
      open: (uri, mode) => open(new URL(uri), mode),
      close: (file) => file.close(),
      stat(fd) {
        const { size, mtimeNs } = fstatSync(fd, { bigint: true })
        return { size: Number(size), mtimeNs }
      },
      read: (fd, bytes) => readSync(fd, new Uint8Array(bytes)),
      write: (fd, bytes) => writeSync(fd, new Uint8Array(bytes)),
      truncate: ftruncateSync,
      fsync: fsyncSync,
    },
  },
  '@kit.ArkTS': {
    util: {
      TextDecoder: {
        create: (encoding, options) => ({
          decodeToString: (bytes) => new TextDecoder(encoding, options).decode(bytes),
        }),
      },
      TextEncoder: { create: () => ({ encodeInto: (text) => new TextEncoder().encode(text) }) },
    },
  },
}
const { outputText } = ts.transpileModule(await readFile(source + '/ets/DocumentBridge.ets', 'utf8'), {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
})
const exports = {}
runInNewContext(outputText, { exports, require: (name) => kits[name] })
const bridge = new exports.DocumentBridge()
const temp = await mkdtemp(join(tmpdir(), 'hellomark-'))
const select = (name) => choices.push(name ? [pathToFileURL(join(temp, name)).href] : [])
const browser = await chromium.launch({ channel: process.env.BROWSER_CHANNEL || 'chrome' })
try {
  console.log('Chrome', browser.version())
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  const errors = []
  page.on('pageerror', (e) => errors.push(e.message))
  page.on('download', () => errors.push('Unexpected browser download'))
  page.on('filechooser', () => errors.push('Unexpected browser file chooser'))
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    if (
      url.origin !== origin ||
      !/^\/(index\.html|mark\.png|assets\/[\w.-]+\.(js|css))$/.test(url.pathname)
    ) {
      errors.push('Unknown resource: ' + url.href)
      return route.abort()
    }
    return route.fulfill({ path: web + url.pathname })
  })
  for (const method of ['pick', 'read', 'write'])
    await page.exposeFunction('native_' + method, bridge[method].bind(bridge))
  await page.addInitScript(() => {
    window.helloMarkFiles = {
      pick: window.native_pick,
      read: window.native_read,
      write: window.native_write,
    }
  })
  await page.goto(origin + '/index.html')
  await expect(page.locator('.cm-placeholder')).toHaveText('开始写作…')
  await expect(page.locator('.file-row')).toHaveCount(0)
  await page.emulateMedia({ colorScheme: 'dark' })
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
  await page.emulateMedia({ colorScheme: 'light' })
  await page.getByRole('button', { name: '文件菜单' }).click()
  await expect(page.getByText('打开文件夹…')).toHaveCount(0)
  await page.keyboard.press('Escape')
  const editor = page.getByLabel('Markdown 编辑区')
  const press = (key) => editor.press('Control+' + key)
  const title = (name) => expect(page).toHaveTitle(name + ' — HelloMark')
  const file = '中文 文稿.md'
  const path = join(temp, file)
  const initial = '\ufeff# 文件测试\r\n\r\n正文\r\n'
  await writeFile(path, initial)
  await assert.rejects(bridge.read(path), /重新选择/)
  await assert.rejects(bridge.write(path, 'wrong', ''), /重新选择/)
  await writeFile(join(temp, 'bad.md'), Buffer.from([0xff, 0xfe, 0x41]))
  select('bad.md')
  await assert.rejects(bridge.read(await bridge.pick('', '')), /utf-8/i)
  selections.length = 0
  select()
  await press('o')
  await expect.poll(() => selections.length).toBe(1)
  await title('未命名.md')
  await writeFile(join(temp, '排版.md'), await readFile('tests/fixtures/workspace/渲染引擎.md'))
  select('排版.md')
  await press('o')
  await title('排版.md')
  await expect(page.locator('.outline button')).toHaveCount(3)
  await expect(page.locator('.code-widget .syntax-keyword').first()).toHaveCSS(
    'color',
    'rgb(129, 64, 174)',
  )
  await expect(page.locator('.code-widget .syntax-function').first()).toHaveCSS(
    'color',
    'rgb(32, 90, 179)',
  )
  await expect(page.locator('.file-row.selected')).toHaveCSS('background-color', 'rgb(229, 229, 229)')
  await mkdir('test-results', { recursive: true })
  await page.screenshot({ path: 'test-results/harmony-web.png' })
  selections.length = 0
  select(file)
  await press('o')
  await title(file)
  await page.locator('.cm-line').filter({ hasText: '正文' }).click()
  await page.keyboard.press('End')
  const cdp = await page.context().newCDPSession(page)
  await cdp.send('Input.imeSetComposition', { text: 'hongmeng', selectionStart: 8, selectionEnd: 8 })
  await cdp.send('Input.insertText', { text: '鸿蒙' })
  await expect(editor).toContainText('正文鸿蒙')
  await press('s')
  await title(file)
  assert.equal(await readFile(path, 'utf8'), initial.replace('正文', '正文鸿蒙'))
  assert.deepEqual(selections, ['open'])
  await press('n')
  await title('未命名.md')
  select(file)
  await press('o')
  await title(file)
  await expect(editor).toContainText('正文鸿蒙')
  await press('/')
  await expect(editor).toContainText('# 文件测试')
  await press('/')
  console.log(
    'PASS packaged assets, outline, highlighting, picker, IME events, BOM/CRLF, save and reopen',
  )

  await page.keyboard.insertText('本地修改')
  await writeFile(path, '外部修改')
  await press('s')
  await expect(page.getByText('文件已在外部修改')).toBeVisible()
  assert.equal(await readFile(path, 'utf8'), '外部修改')
  select()
  await page.getByRole('button', { name: '另存为', exact: true }).click()
  await expect.poll(() => selections.at(-1)).toBe(file)
  await title('• ' + file)
  select('副本.md')
  await press('Shift+s')
  await title('副本.md')
  assert.ok((await readFile(join(temp, '副本.md'), 'utf8')).includes('本地修改'))
  await press('n')
  await title('未命名.md')
  await page.keyboard.insertText('新建文档')
  select('新建.md')
  await press('s')
  await title('新建.md')
  assert.equal(selections.at(-1), '未命名.md')
  assert.equal(await readFile(join(temp, '新建.md'), 'utf8'), '新建文档')
  await editor.press('ControlOrMeta+a')
  await page.keyboard.insertText('短')
  await press('s')
  await title('新建.md')
  assert.equal(await readFile(join(temp, '新建.md'), 'utf8'), '短')
  await editor.press('ControlOrMeta+a')
  await page.keyboard.press('Backspace')
  await press('s')
  await title('新建.md')
  assert.equal(await readFile(join(temp, '新建.md'), 'utf8'), '')
  console.log('PASS conflict, cancelled save, save as, new file, truncate to empty')

  const png = (await readFile('public/mark.png')).toString('base64')
  await editor.evaluate((el, data) => {
    const transfer = new DataTransfer()
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0))
    transfer.items.add(new File([bytes], '图片.png', { type: 'image/png' }))
    el.dispatchEvent(
      new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: transfer }),
    )
  }, png)
  await expect(page.locator('img.md-picture')).toBeVisible()
  await press('s')
  await title('新建.md')
  assert.equal(
    await readFile(join(temp, '新建.md'), 'utf8'),
    '![图片.png](data:image/png;base64,' + png + ')',
  )
  console.log('PASS pasted image and saved Markdown via document bridge')

  const paragraph = '用中文和 English 连续编写长篇 Markdown 文档。\n\n'
  const data = '# 长文\n\n' + paragraph.repeat(179999) + paragraph.replace('用中文', '文末行')
  await writeFile(path, data)
  select(file)
  const started = performance.now()
  await press('o')
  await title(file)
  const line = page.locator('.cm-line').filter({ hasText: '用中文' }).first()
  await expect(line).toBeVisible({ timeout: 15000 })
  const openMs = Math.round(performance.now() - started)
  const count = () =>
    page
      .locator('footer span')
      .innerText()
      .then((value) => Number(value.replace(/\D/g, '')))
  await expect.poll(count).toBeGreaterThan(1000000)
  const before = await count()
  const scroll = page.locator('.cm-scroller')
  await scroll.evaluate((el) => {
    el.scrollTop = el.scrollHeight
  })
  await expect(page.locator('.cm-line').filter({ hasText: '文末行' })).toBeInViewport()
  assert.ok((await page.locator('.cm-line').count()) < 500)
  await scroll.evaluate((el) => {
    el.scrollTop = 0
  })
  await expect(page.locator('.md-h1')).toBeInViewport()
  await line.click()
  await page.keyboard.press('Home')
  await page.evaluate(() => {
    window.frameTimes = []
    document.addEventListener(
      'beforeinput',
      () => {
        const start = performance.now()
        requestAnimationFrame(() =>
          requestAnimationFrame(() => {
            window.frameTimes.push(Math.round(performance.now() - start))
          }),
        )
      },
      true,
    )
  })
  const statsMs = []
  for (let i = 1; i <= 5; i++) {
    const start = performance.now()
    await page.keyboard.insertText('测')
    await page.waitForFunction(
      (expected) =>
        Number(document.querySelector('footer span').textContent.replace(/\D/g, '')) === expected,
      before + i,
    )
    statsMs.push(Math.round(performance.now() - start))
  }
  await press('s')
  await title(file)
  const saved = await readFile(path, 'utf8')
  assert.ok(saved === data.replace('用中文', '测测测测测用中文'), 'Large document changed unexpectedly')
  const twoFramesMs = await page.evaluate(() => window.frameTimes)
  assert.equal(twoFramesMs.length, 5)
  assert.deepEqual(errors, [])
  assert.equal(choices.length, 0)
  console.log(
    'PASS large document',
    JSON.stringify({ bytes: Buffer.byteLength(data), openMs, twoFramesMs, statsMs }),
  )
} finally {
  await browser.close()
  await rm(temp, { recursive: true, force: true })
}
