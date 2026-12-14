import { test, expect } from '@playwright/test'
import { readFile } from 'node:fs/promises'

test.beforeEach(async ({ page }) => {
  page.on('pageerror', (error) => {
    throw error
  })
  await page.goto('/')
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎', { timeout: 10000 })
})

test('renders the reference document and controls at desktop and compact widths', async ({ page }) => {
  await expect(page.locator('.file-row.selected')).toContainText('渲染引擎.md')
  await expect(page.locator('.outline button')).toHaveCount(3)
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
  await page.locator('.task-box').last().check()
  await page.getByRole('button', { name: '切换源码模式' }).click()
  await expect(page.locator('.cm-content')).toContainText('- [x] 测试长文滚动')
  await page.keyboard.press('ControlOrMeta+z')
  await expect(page.locator('.cm-content')).toContainText('- [ ] 测试长文滚动')
  await page.getByRole('button', { name: '切换即时排版' }).click()
  const cell = page.locator('td input').first()
  await cell.click()
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.insertText('保存文档')
  await page.keyboard.press('Tab')
  await expect(page.locator('td input').nth(1)).toBeFocused()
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
  await page.locator('.file-row').filter({ hasText: '系统架构.md' }).click()
  await page.getByRole('button', { name: '放弃更改' }).click()
  await expect(page.locator('.md-h1')).toHaveText('系统架构')
  await page.getByRole('button', { name: '后退' }).click()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
})

test('quick open, outline, search and settings', async ({ page }) => {
  await page.getByRole('button', { name: /快速打开/ }).click()
  await page.getByPlaceholder('搜索文件名或路径').fill('产品概述')
  await page.keyboard.press('Enter')
  await expect(page.locator('.md-h1')).toHaveText('欢迎使用 HelloMD')
  await page.getByRole('button', { name: '管理文件' }).click()
  await page.getByRole('button', { name: '查找和替换' }).click()
  await expect(page.locator('.cm-search')).toBeVisible()
  await page.keyboard.press('Escape')
  await page.getByRole('button', { name: /设置/ }).click()
  await page.getByRole('button', { name: '完成' }).click()
})

test('opens a real UTF-8 file, keeps BOM and CRLF through edits and download', async ({ page }) => {
  const [dialog] = await Promise.all([
    page.waitForEvent('filechooser'),
    page.keyboard.press('ControlOrMeta+o'),
  ])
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
    const [dialog] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.keyboard.press('ControlOrMeta+o'),
    ])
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
  const verify = async (selector: string) => {
    const keyword = page.locator(selector + ' .syntax-keyword').first()
    await expect(keyword).toHaveText('fn')
    await expect(keyword).toHaveCSS('color', 'rgb(129, 64, 174)')
    await expect(page.locator(selector + ' .syntax-function').first()).toHaveCSS(
      'color',
      'rgb(32, 90, 179)',
    )
    await expect(page.locator(selector + ' .syntax-type').first()).toHaveText('Edit')
    await expect(page.locator('.file-row.selected')).toHaveCSS('background-color', 'rgb(226, 226, 226)')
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
  const [picker] = await Promise.all([
    page.waitForEvent('filechooser'),
    page.keyboard.press('ControlOrMeta+o'),
  ])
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
