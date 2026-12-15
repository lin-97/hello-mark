import { test, expect, type Page } from '@playwright/test'
import { resolve } from 'node:path'
import { readFile } from 'node:fs/promises'

async function openFileChooser(page: Page) {
  const chooser = page.waitForEvent('filechooser')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+o')
  return chooser
}

test.beforeEach(async ({ page }) => {
  page.on('pageerror', (error) => {
    throw error
  })
  await page.goto('/')
  await expect(page.locator('.cm-placeholder')).toHaveText('开始写作…', { timeout: 10000 })
})

async function openWorkspace(page: Page) {
  const chooser = page.waitForEvent('filechooser')
  await page.getByRole('button', { name: '打开文件夹', exact: true }).click()
  await (await chooser).setFiles(resolve('tests/fixtures/workspace'))
  await page.locator('.file-row').filter({ hasText: '渲染引擎.md' }).click()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎', { timeout: 10000 })
  await expect(page.locator('.outline button')).toHaveCount(3)
}

test('renders the reference document and controls at desktop and compact widths', async ({ page }) => {
  await openWorkspace(page)
  await expect(page).toHaveTitle('渲染引擎.md — HelloMark')
  await expect(page.getByRole('button', { name: '文件菜单' })).toHaveText('HelloMark')
  await expect(page.locator('.file-row.selected')).toContainText('渲染引擎.md')
  await expect(page.locator('.task-box')).toHaveCount(2)
  await expect(page.locator('table td')).toHaveCount(9)
  await page.screenshot({ path: 'test-results/desktop.png' })
  await page.setViewportSize({ width: 960, height: 650 })
  await expect(page.locator('.outline')).toBeHidden()
  await expect(page.locator('.md-h1')).toBeVisible()
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(960)
  await page.screenshot({ path: 'test-results/compact.png' })
  await page.getByRole('button', { name: '专注模式' }).click()
  await expect(page.locator('.sidebar')).toBeHidden()
  await page.keyboard.press('Escape')
  await expect(page.locator('.sidebar')).toBeVisible()
})

test('edit task, toggle source, undo, edit table, tab to next cell, save Markdown', async ({ page }) => {
  await openWorkspace(page)
  await page.locator('.task-box').last().check()
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await expect(page.locator('.cm-content')).toContainText('- [x] 测试长文滚动')
  await page.keyboard.press('ControlOrMeta+z')
  await expect(page.locator('.cm-content')).toContainText('- [ ] 测试长文滚动')
  await page.getByRole('button', { name: '切换即时排版' }).click()
  await page.locator('td').first().click()
  const cell = page.locator('td input')
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.insertText('保存文档')
  await page.keyboard.press('Tab')
  await expect(cell).toBeFocused()
  await expect(cell).toHaveAttribute('aria-label', '表格第1行第2列')
  const download = page.waitForEvent('download')
  await page.keyboard.press('ControlOrMeta+s')
  const text = await readFile(await (await download).path(), 'utf8')
  expect(text).toContain('| 保存文档 | 1 MB | ≤ 500 ms |')
  expect(text).toContain('- [ ] 测试长文滚动')
})

test('create a note, restore local draft, confirm before switching and navigate back', async ({
  page,
}) => {
  await page.getByRole('button', { name: '新建文档' }).click()
  await page.keyboard.insertText('# 新建笔记')
  await page.keyboard.press('Enter')
  await page.keyboard.insertText('混合 input 和中文 😀')
  await expect(page.locator('.md-h1')).toContainText('新建笔记')
  await page.waitForTimeout(850)
  await page.reload()
  await expect(page.locator('.cm-content')).toContainText('混合 input 和中文 😀')
  const chooser = page.waitForEvent('filechooser')
  await page.getByRole('button', { name: '打开文件夹', exact: true }).click()
  await page.getByRole('button', { name: '放弃更改' }).click()
  await (await chooser).setFiles(resolve('tests/fixtures/workspace'))
  await page.locator('.file-row').filter({ hasText: '渲染引擎.md' }).click()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
  await page.locator('.file-row').filter({ hasText: '系统架构.md' }).click()
  await expect(page.locator('.md-h1')).toHaveText('系统架构')
  await page.getByRole('button', { name: '后退' }).click()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
})

test('quick open, outline, search and settings', async ({ page }) => {
  await openWorkspace(page)
  await page.getByRole('button', { name: /快速打开/ }).click()
  await page.getByPlaceholder('搜索文件名或路径').fill('系统架构')
  await page.keyboard.press('Enter')
  await expect(page.locator('.md-h1')).toHaveText('系统架构')
  await page.getByRole('button', { name: '文件服务' }).click()
  await page.getByRole('button', { name: '查找和替换' }).click()
  await expect(page.locator('.cm-search')).toBeVisible()
  await page.keyboard.press('Escape')
  await page.getByRole('button', { name: /设置/ }).click()
  await page.getByRole('button', { name: '完成' }).click()
})

test('opens a real UTF-8 file, keeps BOM and CRLF through edits and download', async ({ page }) => {
  const dialog = await openFileChooser(page)
  await dialog.setFiles({
    name: '测试.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from('\ufeff# 日记\r\n\r\n今天 🙂\r\n'),
  })
  await expect(page.locator('.md-h1')).toHaveText('日记')
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await page.keyboard.press('ControlOrMeta+End')
  await page.keyboard.insertText('完成')
  const download = page.waitForEvent('download')
  await page.keyboard.press('ControlOrMeta+s')
  const data = await readFile(await (await download).path(), 'utf8')
  expect(data).toBe('\ufeff# 日记\r\n\r\n今天 🙂\r\n完成')
})

for (const count of [19000, 180000])
  test('large file preserves edits while switching modes, paragraphs ' + count, async ({ page }) => {
    const dialog = await openFileChooser(page)
    const data = Buffer.from(
      '# 长文\n\n' + '用中文和 English 连续编写长篇 Markdown 文档。\n\n'.repeat(count),
    )
    const start = Date.now()
    await dialog.setFiles({ name: '大文档.md', mimeType: 'text/markdown', buffer: data })
    await expect(page.locator('.md-h1')).toHaveText('长文')
    console.log(
      data.byteLength +
        ' bytes, file selection through heading visible assertion: ' +
        (Date.now() - start) +
        ' ms',
    )
    await page.getByRole('button', { name: '切换源码模式' }).click()
    await page.keyboard.press('ControlOrMeta+Home')
    await page.keyboard.insertText('新增段落\n')
    await page.getByRole('button', { name: '切换即时排版' }).click()
    await expect(page.locator('.cm-line').first()).toHaveText('新增段落')
  })

test('Rust uses the same syntax colors in preview, inline editing and source', async ({ page }) => {
  await openWorkspace(page)
  const verify = async (selector: string) => {
    const keyword = page.locator(selector + ' .syntax-keyword').first()
    await expect(keyword).toHaveText('fn')
    await expect(keyword).toHaveCSS('color', 'rgb(129, 64, 174)')
    await expect(page.locator(selector + ' .syntax-function').first()).toHaveCSS(
      'color',
      'rgb(32, 90, 179)',
    )
    await expect(page.locator(selector + ' .syntax-type').first()).toHaveText('Edit')
    await expect(page.locator('.file-row.selected')).toHaveCSS('background-color', 'rgb(229, 229, 229)')
  }
  await verify('.code-widget')
  await page.screenshot({ path: 'test-results/highlight.png' })
  await page.locator('.code-widget .syntax-keyword').first().click()
  await verify('.md-code-line')
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await verify('.source-mode')
})

test('language-aware code blocks distinguish JS strings and numbers and preserve Markdown', async ({
  page,
}) => {
  const picker = await openFileChooser(page)
  const text = [
    '# 配色',
    '',
    '```js',
    'const message = "true"; // 测试',
    'console.log(message, 123);',
    '```',
    '',
    '```go',
    'package main',
    'func main() {}',
    '```',
    '',
    '```python',
    'def hello():',
    '    return 42',
    '```',
    '',
  ].join('\n')
  await picker.setFiles({ name: '代码.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  const blocks = page.locator('.code-widget')
  await expect(blocks).toHaveCount(3)
  await expect(blocks.nth(0).locator('.syntax-string')).toHaveText('"true"')
  await expect(blocks.nth(0).locator('.syntax-comment')).toHaveText('// 测试')
  await expect(blocks.nth(0).locator('.syntax-value')).toHaveText('123')
  await expect(blocks.nth(1).locator('.syntax-keyword').first()).toHaveText('package')
  await expect(blocks.nth(2).locator('.syntax-keyword').first()).toHaveText('def')
  await expect(page.locator('.md-h1 .syntax-keyword')).toHaveCount(0)
  const download = page.waitForEvent('download')
  await page.keyboard.press('ControlOrMeta+s')
  expect(await readFile(await (await download).path(), 'utf8')).toBe(text)
})

test('compact outline opens, filters and jumps without resizing the editor', async ({ page }) => {
  await openWorkspace(page)
  await page.setViewportSize({ width: 1024, height: 700 })
  await expect(page.locator('.outline')).toBeHidden()
  const editor = page.locator('.editor-area')
  const before = await editor.boundingBox()
  await page.getByRole('button', { name: '文档大纲' }).click()
  const input = page.getByPlaceholder('定位标题')
  await expect(page.locator('.floating button')).toHaveCount(4)
  await page.screenshot({ path: 'test-results/outline.png' })
  await input.fill('验证')
  await expect(page.locator('.floating button')).toHaveText('验证清单')
  expect(await editor.boundingBox()).toEqual(before)
  await input.press('Enter')
  await expect(input).toBeHidden()
  await expect(page.locator('.cm-content')).toBeFocused()
  await page.keyboard.press('ControlOrMeta+Shift+k')
  await expect(input).toBeFocused()
  await page.keyboard.press('Escape')
  await expect(input).toBeHidden()
})

test('workspace text search opens the matching line', async ({ page }) => {
  await openWorkspace(page)
  await page.keyboard.press('ControlOrMeta+Shift+f')
  const field = page.getByPlaceholder('搜索 Markdown 正文')
  await field.fill('临时文件')
  await expect(page.locator('.results')).toContainText('系统架构.md')
  await expect(page.locator('.results mark').first()).toHaveText('临时文件')
  await page.screenshot({ path: 'test-results/workspace-search.png' })
  await field.press('Enter')
  await expect(page.locator('.md-h1')).toHaveText('系统架构')
  await expect
    .poll(() => page.evaluate(() => getSelection()?.anchorNode?.textContent))
    .toContain('Rust 负责读取')
  await expect.poll(() => page.evaluate(() => getSelection()?.toString())).toBe('临时文件')
})

test('table controls float, resize, align, add and delete without shifting on focus', async ({
  page,
}) => {
  await openWorkspace(page)
  await page.locator('.code-widget .syntax-keyword').first().waitFor()
  const below = page.locator('.md-h2').last()
  const y = async () => (await below.boundingBox())!.y
  const before = await y()
  await page.locator('td').first().click()
  const cell = page.locator('td input')
  await expect(page.locator('.table-tools')).toBeVisible()
  expect(await y()).toBe(before)
  await page.screenshot({ path: 'test-results/table-edit.png' })
  await cell.click({ button: 'right' })
  await page.getByRole('button', { name: '居中对齐' }).click()
  await expect(cell).toHaveCSS('text-align', 'center')
  await cell.press('ControlOrMeta+Enter')
  await expect(page.locator('table tr')).toHaveCount(5)
  await expect(cell).toBeFocused()
  await expect(cell).toHaveAttribute('aria-label', '表格第2行第1列')
  await cell.click({ button: 'right' })
  await page.getByRole('button', { name: '删行' }).click()
  await expect(page.locator('table tr')).toHaveCount(4)
  await page.locator('td').last().click()
  await page.locator('td input').press('Tab')
  await expect(page.locator('table tr')).toHaveCount(5)
  const header = page.locator('th').first()
  const width = (await header.boundingBox())!.width
  const handle = (await header.locator('.resize-column').boundingBox())!
  await page.mouse.move(handle.x + 2, handle.y + 8)
  await page.mouse.down()
  await page.mouse.move(handle.x + 66, handle.y + 8)
  await page.mouse.up()
  expect((await header.boundingBox())!.width).toBeGreaterThan(width + 30)
})

test('editing above mapped widgets keeps their targets, Markdown and worker outline in sync', async ({
  page,
}) => {
  await openWorkspace(page)
  const heading = page.locator('.md-h2').first()
  await heading.click()
  await page.keyboard.press('End')
  await page.keyboard.insertText('（局部刷新）')
  await expect(page.locator('.outline')).toContainText('局部刷新')
  await page.locator('.task-box').last().check()
  await page.locator('td').first().click()
  const cell = page.locator('td input').first()
  await cell.fill('测|试')
  await expect(cell).toBeFocused()
  await page.getByRole('button', { name: '切换源码模式' }).click()
  const source = page.locator('.cm-content')
  await expect(source).toContainText('## 增量解析（局部刷新）')
  await expect(source).toContainText('| 测\\|试 | 1 MB |')
  await expect(source).toContainText('- [x] 测试长文滚动')
})

test('restores cursor, scroll and undo for saved files and discards unsaved changes', async ({
  page,
}) => {
  await openWorkspace(page)
  const dialog = await openFileChooser(page)
  await dialog.setFiles({
    name: '会话.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from('# 会话\n\n' + '段落内容\n\n'.repeat(180) + '结尾'),
  })
  await expect(page.locator('.md-h1')).toHaveText('会话')
  await page.keyboard.press('ControlOrMeta+End')
  await page.keyboard.insertText('已写入')
  await expect(page.locator('.cm-content')).toContainText('结尾已写入')
  const download = page.waitForEvent('download')
  await page.keyboard.press('ControlOrMeta+s')
  await download
  await expect(page.locator('[aria-label="未保存"]')).toHaveCount(0)
  const scroll = () => page.locator('.cm-scroller').evaluate((el) => el.scrollTop)
  await expect.poll(scroll).toBeGreaterThan(1000)
  // CodeMirror estimates offscreen line heights. Compare the visible text itself.
  const ending = page.locator('.cm-line').filter({ hasText: '结尾已写入' })
  const position = async () => (await ending.boundingBox())!.y
  const before = await position()
  await page.locator('.file-row').filter({ hasText: '系统架构.md' }).click()
  await page.getByRole('button', { name: '后退' }).click()
  await expect(page.locator('.cm-content')).toContainText('结尾已写入')
  await expect.poll(async () => Math.abs((await position()) - before)).toBeLessThan(3)
  await page.keyboard.press('ControlOrMeta+z')
  await expect(page.locator('.cm-content')).not.toContainText('已写入')
  await page.keyboard.insertText('追加')
  await expect(page.locator('.cm-content')).toContainText('结尾追加')
  await page.locator('.file-row').filter({ hasText: '系统架构.md' }).click()
  await page.getByRole('button', { name: '放弃更改' }).click()
  await expect(page.locator('.md-h1')).toHaveText('系统架构')
  await page.getByRole('button', { name: '后退' }).click()
  await expect(page.locator('.md-h1')).toHaveText('会话')
  await page.keyboard.press('ControlOrMeta+End')
  await expect(page.locator('.cm-content')).toContainText('结尾已写入')
})

test('large outlines keep a bounded DOM and allow jumping to the last heading', async ({ page }) => {
  const dialog = await openFileChooser(page)
  const text =
    '# 长大纲\n\n' +
    Array.from({ length: 5000 }, (_, i) => '## 小节 ' + (i + 1) + '\n\n段落内容\n\n').join('')
  await dialog.setFiles({ name: '多章节.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  const list = page.locator('.outline-items')
  await expect(list.locator('button').first()).toHaveText('小节 1')
  expect(await list.locator('button').count()).toBeLessThan(50)
  await list.evaluate((el) => {
    el.scrollTop = el.scrollHeight
  })
  const last = list.getByRole('button', { name: '小节 5000' })
  await last.click()
  await expect(page.locator('.md-h2').filter({ hasText: '小节 5000' })).toBeInViewport()
  await page.keyboard.press('ControlOrMeta+Shift+k')
  await page.getByPlaceholder('定位标题').fill('小节 3200')
  await page.keyboard.press('Enter')
  await expect(page.locator('.md-h2').filter({ hasText: '小节 3200' })).toBeInViewport()
})

test('deleting and restoring a fence reparses the affected blocks', async ({ page }) => {
  const dialog = await openFileChooser(page)
  const text = ['# 样例', '', '~~~', 'plain', '~~~', '', '## 标题', '', '- [ ] 任务'].join('\n')
  await dialog.setFiles({ name: '区块.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  await page.locator('.code-widget pre div').first().click()
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Home')
  await page.keyboard.press('Delete')
  await expect(page.locator('.md-h2')).toHaveCount(0)
  await expect(page.locator('.task-box')).toHaveCount(0)
  await page.keyboard.press('ControlOrMeta+z')
  await expect(page.locator('.md-h2')).toHaveText('标题')
  await expect(page.locator('.task-box')).toHaveCount(1)
})

test('desktop IPC mock defers offscreen images, restores dimensions and checks revision on focus', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const calls: string[] = []
    Object.assign(window, {
      isTauri: true,
      calls,
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (
          cmd: string,
          args: { revision?: string },
          options: { headers: Record<string, string> },
        ) => {
          if (cmd === 'take_open_file') return '/workspace/图片.md'
          if (cmd === 'read_document') {
            calls.push(cmd + ':' + (args.revision ?? 'initial'))
            if (args.revision === 'a'.repeat(64)) return new ArrayBuffer(0)
            const text =
              '\ufeff# 图片测试\r\n\r\n' + '文字\r\n\r\n'.repeat(80) + '![图](assets/a.png)\r\n\r\n结尾'
            return new TextEncoder().encode('a'.repeat(64) + text).buffer
          }
          if (cmd === 'save_image') {
            if (!(args instanceof ArrayBuffer) || !args.byteLength) throw Error('Expected image bytes')
            calls.push(
              [
                cmd,
                decodeURIComponent(options.headers['x-document']),
                options.headers['x-extension'],
              ].join(':'),
            )
            return 'assets/pasted.png'
          }
          if (cmd === 'read_image') {
            calls.push(cmd)
            const canvas = document.createElement('canvas')
            canvas.width = 240
            canvas.height = 100
            return new Promise((resolve) =>
              canvas.toBlob(async (blob) => resolve(await blob!.arrayBuffer())),
            )
          }
          return 1
        },
      },
    })
  })
  await page.reload()
  await expect(page.locator('.md-h1')).toHaveText('图片测试')
  const calls = () => page.evaluate(() => (window as Window & { calls: string[] }).calls)
  await page.evaluate(() => window.dispatchEvent(new Event('focus')))
  await expect.poll(calls).toContain('read_document:' + 'a'.repeat(64))
  expect(await calls()).not.toContain('read_image')
  await page.keyboard.press('ControlOrMeta+End')
  const image = page.locator('img.md-picture')
  await expect(image).toHaveJSProperty('naturalWidth', 240)
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await page.getByRole('button', { name: '切换即时排版' }).click()
  await expect(image).toHaveAttribute('width', '240')
  await expect(image).toHaveAttribute('height', '100')
  await pasteImage(page)
  await expect.poll(calls).toContain('save_image:/workspace/图片.md:png')
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await expect(page.locator('.cm-content')).toContainText('![截图.png](assets/pasted.png)')
})

test('collapsing a section hides only descendants, preserves navigation and survives edits', async ({
  page,
}) => {
  const picker = await openFileChooser(page)
  const text = [
    '# 研发笔记',
    '',
    '项目记录',
    '',
    '## 接口',
    '',
    '### 请求',
    '',
    '#### 参数',
    '',
    '### 响应',
    '',
    '## 验收',
    '',
    '### 清单',
  ].join('\n')
  await picker.setFiles({ name: '大纲测试.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  const outline = page.locator('.outline:not(.floating)')
  await outline.getByRole('button', { name: '折叠接口' }).click()
  await expect(outline.locator('.heading-link')).toHaveText(['接口', '验收', '清单'])
  await page.screenshot({ path: 'test-results/folded-outline.png' })
  await page.locator('.cm-line').filter({ hasText: '项目记录' }).click()
  await page.keyboard.press('End')
  await page.keyboard.insertText(' 更新')
  await page.keyboard.press('Enter')
  await page.keyboard.insertText('## 实现')
  await expect(outline.locator('.heading-link')).toHaveText(['实现', '接口', '验收', '清单'])
  await page.keyboard.press('ControlOrMeta+Shift+k')
  const input = page.getByPlaceholder('定位标题')
  await input.fill('参数')
  await input.press('Enter')
  await expect(page.locator('.cm-content')).toBeFocused()
  await outline.getByRole('button', { name: '展开接口' }).click()
  await expect(outline.locator('.heading-link')).toHaveText([
    '实现',
    '接口',
    '请求',
    '参数',
    '响应',
    '验收',
    '清单',
  ])
})

test('async outline follows code fences, undo and distinct top-level headings', async ({ page }) => {
  const picker = await openFileChooser(page)
  const text = '# 第一章\n\n~~~\n## 代码注释\n~~~\n\n# 第二章\n\n正文'
  await picker.setFiles({ name: '长篇.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  const titles = page.locator('.outline .heading-link')
  await expect(titles).toHaveText(['第一章', '第二章'])
  await page.getByRole('button', { name: '切换源码模式' }).click()
  const start = page.locator('.cm-line').filter({ hasText: '~~~' }).first()
  await start.click()
  await page.keyboard.press('Home')
  await page.keyboard.press('Delete')
  await expect(titles).toHaveText(['代码注释'])
  await page.keyboard.press('ControlOrMeta+z')
  await expect(titles).toHaveText(['第一章', '第二章'])
})

async function pasteImage(page: Page, path = 'public/mark.png') {
  const png = (await readFile(path)).toString('base64')
  await page.getByLabel('Markdown 编辑区').evaluate((editor, data) => {
    const transfer = new DataTransfer()
    transfer.setData('text/plain', '图像说明')
    const bytes = Uint8Array.from(atob(data), (c) => c.charCodeAt(0))
    transfer.items.add(new File([bytes], '截[图].png', { type: 'image/png' }))
    editor.dispatchEvent(
      new ClipboardEvent('paste', {
        bubbles: true,
        cancelable: true,
        clipboardData: transfer,
      }),
    )
  }, png)
  return png
}

test('starts empty and removes legacy sample links without resetting preferences', async ({ page }) => {
  await page.evaluate(() => {
    localStorage.setItem('prefs', JSON.stringify({ size: 19, width: 800, leading: 1.8 }))
    localStorage.setItem('recent', JSON.stringify(['guide:/技术方案/渲染引擎.md', '/notes/工作.md']))
    localStorage.setItem('stars', JSON.stringify(['guide:/技术方案/渲染引擎.md']))
  })
  await page.reload()
  await expect(page).toHaveTitle('未命名.md — HelloMark')
  await expect(page.locator('.cm-content')).toBeFocused()
  await expect(page.locator('.cm-placeholder')).toHaveCSS('font-size', '19px')
  await expect(page.locator('.file-row, .outline, [aria-label="未保存"]')).toHaveCount(0)
  await expect(page.locator('footer span')).toHaveText('0 字')
  await page.screenshot({ path: 'test-results/start.png' })
  await page.getByRole('button', { name: '文件菜单' }).click()
  await expect(page.getByRole('menuitem', { name: '示例文档' })).toHaveCount(0)
  await page.keyboard.press('Escape')
  await page.getByRole('button', { name: '最近打开' }).click()
  await expect(page.locator('.result')).toHaveCount(1)
  await expect(page.locator('.result')).toContainText('工作.md')
  await page.keyboard.press('Escape')
  await page.getByRole('button', { name: '收藏' }).click()
  await expect(page.locator('.result')).toHaveCount(0)
})

test('pastes a screenshot into a new note, undoes, saves and reopens it intact', async ({ page }) => {
  const editor = page.getByLabel('Markdown 编辑区')
  const image = page.locator('img.md-picture')
  await page.keyboard.insertText('正文')
  const png = await pasteImage(page, 'docs/editor.png')
  await expect(image).toBeVisible()
  await expect.poll(() => image.evaluate((el: HTMLImageElement) => el.naturalWidth)).toBeGreaterThan(0)
  await expect(page.locator('footer span')).toHaveText('2 字')
  await editor.press('Backspace')
  await expect(editor).toHaveText('正文')
  await editor.press('ControlOrMeta+z')
  await expect(image).toBeVisible()
  const download = page.waitForEvent('download')
  await editor.press('ControlOrMeta+s')
  const buffer = await readFile(await (await download).path())
  expect(buffer.toString()).toBe('正文![截图.png](data:image/png;base64,' + png + ')')
  const picker = await openFileChooser(page)
  await picker.setFiles({ name: '粘贴.md', mimeType: 'text/markdown', buffer })
  await expect(page).toHaveTitle('粘贴.md — HelloMark')
  await expect(image).toBeVisible()
  await editor.press('ControlOrMeta+/')
  await expect(page.locator('.source-mode')).toContainText('data:image/png;base64,')
  await editor.press('ControlOrMeta+/')
  await expect(image).toBeVisible()
})

test('theme follows the system, supports overrides and restores the selected mode', async ({ page }) => {
  const canvas = page.locator('.canvas')
  const toggle = page.getByRole('button', { name: '切换主题' })
  await openWorkspace(page)
  await page.emulateMedia({ colorScheme: 'dark' })
  await expect(canvas).toHaveCSS('background-color', 'rgb(32, 32, 32)')
  await expect(page.locator('.syntax-keyword').first()).toHaveCSS('color', 'rgb(210, 168, 255)')
  await expect(page.locator('.syntax-function').first()).toHaveCSS('color', 'rgb(146, 196, 255)')
  await expect(page.locator('.file-row.selected')).toHaveCSS('background-color', 'rgb(65, 65, 65)')
  await page.screenshot({ path: 'test-results/dark.png' })
  await toggle.click()
  await page.getByRole('menuitem', { name: '浅色' }).click()
  await expect(canvas).toHaveCSS('background-color', 'rgb(255, 255, 255)')
  await page.emulateMedia({ colorScheme: 'light' })
  await page.getByRole('button', { name: /设置/ }).click()
  await expect(page.getByRole('button', { name: '浅色' })).toHaveAttribute('aria-pressed', 'true')
  await page.getByRole('button', { name: '深色' }).click()
  await expect(canvas).toHaveCSS('background-color', 'rgb(32, 32, 32)')
  await page.screenshot({ path: 'test-results/settings-dark.png' })
  await page.getByRole('button', { name: '完成' }).click()
  await page.reload()
  await expect(canvas).toHaveCSS('background-color', 'rgb(32, 32, 32)')
  await toggle.click()
  await expect(page.getByRole('menuitem', { name: '深色' }).locator('svg')).toBeVisible()
  await page.getByRole('menuitem', { name: '跟随系统' }).click()
  await expect(canvas).toHaveCSS('background-color', 'rgb(255, 255, 255)')
  await page.emulateMedia({ colorScheme: 'dark' })
  await expect(canvas).toHaveCSS('background-color', 'rgb(32, 32, 32)')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+Shift+t')
  await expect(canvas).toHaveCSS('background-color', 'rgb(255, 255, 255)')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+Shift+t')
  await expect(canvas).toHaveCSS('background-color', 'rgb(32, 32, 32)')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+Shift+t')
  await page.emulateMedia({ colorScheme: 'light' })
  await expect(canvas).toHaveCSS('background-color', 'rgb(255, 255, 255)')
})

test('large tables window rows while preserving IME, navigation and edits at both ends', async ({
  page,
}) => {
  const table =
    '| ID | 名称 |\n|---|---|\n' +
    Array.from({ length: 1000 }, (_, i) => '| ' + i + ' | 原文 |').join('\n')
  await (
    await openFileChooser(page)
  ).setFiles({
    name: '长表.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from('# 表格\n\n' + table + '\n\n结尾'),
  })
  const scroll = page.locator('.table-scroll')
  const cell = (index: number, column: number) =>
    page.locator('tr[data-row="' + index + '"] [aria-colindex="' + column + '"]')
  await cell(2, 2).click()
  const input = page.locator('table input')
  await expect(input).toBeFocused()
  await input.selectText()
  await page.keyboard.insertText('开始')
  await page.keyboard.press('Tab')
  await expect(input).toHaveValue('1')
  await input.evaluate((el) =>
    el.dispatchEvent(new CompositionEvent('compositionstart', { bubbles: true })),
  )
  await scroll.evaluate((el) => (el.scrollTop = el.scrollHeight))
  await expect(cell(1001, 2)).toBeInViewport()
  await expect(input).toBeFocused()
  await input.evaluate((el) =>
    el.dispatchEvent(new CompositionEvent('compositionend', { bubbles: true })),
  )
  expect(await page.locator('table tr').count()).toBeLessThan(36)
  await cell(1001, 2).click()
  await input.selectText()
  await page.keyboard.insertText('收尾')
  await page.keyboard.press('Tab')
  await expect(input).toHaveAccessibleName('表格第1001行第1列')
  await page.keyboard.insertText('追加')
  await input.click({ button: 'right' })
  await page.getByRole('button', { name: '在右侧插入列' }).click()
  await expect(page.locator('table th')).toHaveCount(3)
  const download = page.waitForEvent('download')
  await page.keyboard.press('ControlOrMeta+s')
  const content = await readFile(await (await download).path(), 'utf8')
  expect(content).toContain('| 0 |  | 开始 |')
  expect(content).toContain('| 999 |  | 收尾 |\n| 追加 |  |  |\n\n结尾')
})

test('windowed code keeps line numbers, syntax highlighting, full copy and undo', async ({
  page,
  context,
}) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  const body = Array.from({ length: 5000 }, (_, i) => 'const n' + i + ' = ' + i + ' // 变量').join('\n')
  const text = '# 片段\n\n正文\n\n```ts\n' + body + '\n```\n\n## 结尾'
  await (
    await openFileChooser(page)
  ).setFiles({ name: '代码.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  await expect(page.locator('.md-numbered .syntax-keyword').first()).toHaveText('const')
  await expect(page.locator('.md-numbered').first()).toHaveAttribute('data-line', '1')
  await page.locator('.cm-line').filter({ hasText: '正文' }).click()
  await page.keyboard.insertText('前文改动')
  await page.getByRole('button', { name: '复制代码' }).click()
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(body)
  const first = page.locator('.md-numbered').first()
  await first.click()
  await page.keyboard.press('Home')
  await page.keyboard.insertText('//')
  await expect(first.locator('.syntax-comment')).toHaveText('//const n0 = 0 // 变量')
  await page.keyboard.press('ControlOrMeta+z')
  await expect(first.locator('.syntax-keyword')).toHaveText('const')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+End')
  await expect(page.locator('.md-h2')).toHaveText('结尾')
  await expect(page.locator('.md-numbered').last()).toHaveAttribute('data-line', '5000')
  await expect(page.locator('.md-numbered').last().locator('.syntax-keyword')).toHaveText('const')
})

test('very large fences highlight the last line after rapid edits and scrolling', async ({ page }) => {
  const body = 'const abc = f(1024) // 变量\n'.repeat(50000)
  await (
    await openFileChooser(page)
  ).setFiles({
    name: '大代码块.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from('# 代码\n\n```ts\n' + body + '```\n\n## 结束'),
  })
  const first = page.locator('.md-numbered').first()
  await expect(first.locator('.syntax-keyword')).toHaveText('const')
  await first.click()
  await page.keyboard.press('Home')
  await page.keyboard.insertText('/')
  await page.keyboard.insertText('/')
  await expect(first.locator('.syntax-comment')).toHaveText('//const abc = f(1024) // 变量')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+End')
  const last = page.locator('.md-numbered[data-line="50000"]')
  await expect(last).toBeInViewport()
  await expect(last.locator('.syntax-keyword')).toHaveText('const', { timeout: 12000 })
  expect(await page.locator('.cm-editor *').count()).toBeLessThan(1500)
})

test('incremental drafts recover successive changes to a large document and clear on save', async ({
  page,
}) => {
  const text = '# 草稿\n\n' + '长文正文\n'.repeat(110000)
  await (
    await openFileChooser(page)
  ).setFiles({ name: '草稿.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  await page.locator('.md-h1').first().click()
  await page.keyboard.press('End')
  const count = () =>
    page.evaluate(
      () =>
        new Promise<number>((resolve) => {
          const db = indexedDB.open('hellomd')
          db.onsuccess = () => {
            const request = db.result.transaction('draft').objectStore('draft').count()
            request.onsuccess = () => {
              resolve(request.result)
              db.result.close()
            }
          }
        }),
    )
  for (const [i, chars] of ['A', 'B', 'C'].entries()) {
    await page.keyboard.insertText(chars)
    await expect.poll(count).toBe(i + 1)
  }
  await page.reload()
  await expect(page.locator('.md-h1').first()).toContainText('草稿ABC')
  const download = page.waitForEvent('download')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+s')
  expect(await readFile(await (await download).path(), 'utf8')).toBe(text.replace('草稿', '草稿ABC'))
  await expect.poll(count).toBe(0)
})

test('first desktop save moves pasted images only, preserves the original on undo and cancels stale search', async ({
  page,
}) => {
  await page.addInitScript(() => {
    const calls: string[] = []
    Object.assign(window, {
      isTauri: true,
      calls,
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (
          cmd: string,
          args: Record<string, unknown>,
          options: { headers: Record<string, string> },
        ) => {
          if (cmd === 'take_open_file' || cmd === 'plugin:updater|check') return null
          if (cmd === 'plugin:dialog|save') return '/workspace/笔记.md'
          if (cmd === 'plugin:dialog|open') return '/workspace'
          if (cmd === 'save_image') {
            calls.push('image:' + decodeURIComponent(options.headers['x-document']))
            return 'assets/screenshot.png'
          }
          if (cmd === 'read_image') return new ArrayBuffer(0)
          if (cmd === 'save_document') {
            calls.push(String(args.text))
            return 'r1'
          }
          if (cmd === 'list_folder') return []
          if (cmd === 'search_folder') {
            calls.push('search:' + args.requestId)
            return new Promise(() => {})
          }
          if (cmd === 'cancel_search') calls.push('cancel:' + args.requestId)
          return 1
        },
      },
    })
  })
  await page.reload()
  await expect(page.locator('.cm-placeholder')).toBeVisible()
  const original = '![原图](data:image/png;base64,AAAA)'
  await page.keyboard.insertText(original + '\n\n')
  const png = await pasteImage(page)
  await expect(page.locator('img.md-picture')).toHaveCount(2)
  const calls = () => page.evaluate(() => (window as Window & { calls: string[] }).calls)
  await page.keyboard.press('ControlOrMeta+s')
  await expect
    .poll(calls)
    .toEqual(['image:/workspace/笔记.md', original + '\n\n![截图.png](assets/screenshot.png)'])
  await page.keyboard.press('ControlOrMeta+z')
  await expect(page.locator('img.md-picture').last()).toHaveAttribute(
    'src',
    'data:image/png;base64,' + png,
  )
  await page.keyboard.press(process.platform === 'darwin' ? 'Meta+Shift+z' : 'Control+y')
  await expect(page).toHaveTitle('笔记.md — HelloMark')
  await page.getByRole('button', { name: '文件菜单' }).click()
  await page.getByRole('menuitem', { name: /打开文件夹/ }).click()
  await expect(page.locator('.cm-placeholder')).toBeVisible()
  await page.keyboard.press('ControlOrMeta+Shift+f')
  const field = page.getByPlaceholder('搜索 Markdown 正文')
  await field.fill('搜索')
  await expect.poll(calls).toContain('search:1')
  await field.fill('新词')
  await expect.poll(calls).toContain('cancel:1')
  await expect.poll(calls).toContain('search:2')
  await page.keyboard.press('Escape')
  await expect.poll(calls).toContain('cancel:2')
  await page.getByRole('button', { name: /设置/ }).click()
  await page.getByLabel('首次保存时将粘贴的图片存入 assets 文件夹').uncheck()
  await page.getByRole('button', { name: '完成' }).click()
  await pasteImage(page)
  await expect(page.locator('img.md-picture')).toHaveCount(1)
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+s')
  await expect.poll(calls).toContain('![截图.png](data:image/png;base64,' + png + ')')
  expect((await calls()).filter((call) => call.startsWith('image:'))).toHaveLength(1)
})
