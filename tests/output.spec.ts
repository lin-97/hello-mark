import { test, expect, type Page } from '@playwright/test'
import { readFile } from 'node:fs/promises'

const sample =
  '# 报告\n\n[TOC]\n\n## 章节\n\n|a|b|\n|-|-|\n|内容|2|\n\n- [x] 完成\n\n```js\nconst a = 3\n```\n\n<script>alert(1)</script>\n\n![示例](data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/w8AAgMBApUclO8AAAAASUVORK5CYII=)\n\n'
const editor = (page: Page) => page.getByLabel('Markdown 编辑区')
async function open(page: Page, text: string) {
  await page.goto('/')
  const chooser = page.waitForEvent('filechooser')
  await editor(page).press('ControlOrMeta+o')
  await (
    await chooser
  ).setFiles({ name: '报告.md', mimeType: 'text/markdown', buffer: Buffer.from(text) })
  await expect(page.locator('.md-h1')).toHaveText('报告')
}
async function menu(page: Page, name: RegExp) {
  await page.getByRole('button', { name: '更多', exact: true }).click()
  await page.getByRole('menuitem', { name }).click()
}

test('only the docked outline hides the editor scrollbar and scrolling still works', async ({
  page,
}) => {
  await open(page, sample + '正文\n\n'.repeat(200))
  const scroll = page.locator('.cm-scroller')
  await expect(scroll).toHaveCSS('scrollbar-width', 'none')
  await scroll.hover()
  await page.mouse.wheel(0, 500)
  await expect.poll(() => scroll.evaluate((el) => el.scrollTop)).toBeGreaterThan(100)
  await page.getByRole('button', { name: '文档大纲' }).click()
  await expect(scroll).toHaveCSS('scrollbar-width', 'auto')
  await page.getByRole('button', { name: '文档大纲' }).click()
  await expect(scroll).toHaveCSS('scrollbar-width', 'none')
  await page.setViewportSize({ width: 900, height: 690 })
  await expect(scroll).toHaveCSS('scrollbar-width', 'auto')
})

test('standalone HTML embeds content, escapes markup and retains outline and highlighting', async ({
  page,
}) => {
  await open(page, sample + '![远程](https://example.org/image.png)')
  const download = page.waitForEvent('download')
  await menu(page, /导出 HTML/)
  const out = await download
  expect(out.suggestedFilename()).toBe('报告.html')
  const html = await readFile(await out.path(), 'utf8')
  expect(html).not.toContain('<script>')
  expect(html).not.toContain('example.org')
  await page.setContent(html)
  await expect(page.locator('article table td')).toHaveCount(2)
  await expect(page.locator('article img')).toHaveAttribute('src', /^data:image/)
  await expect(page.locator('nav a').last()).toHaveAttribute('href', '#章节')
  await expect(page.locator('article .syntax-keyword')).toHaveText('const')
  await expect(page.locator('article')).toContainText('☑ 完成')
})

test('print and PDF contain the full document without editor chrome', async ({ page }) => {
  await open(page, sample + '段落\n\n'.repeat(160) + '文末验收')
  await menu(page, /导出 PDF/)
  await expect(page.locator('.hm-paper')).toContainText('文末验收')
  await page.evaluate(
    () =>
      (window.print = () => {
        document.title = 'print called'
      }),
  )
  await page.getByRole('button', { name: /打开打印窗口/ }).click()
  await expect(page).toHaveTitle('print called')
  await page.emulateMedia({ media: 'print' })
  await expect(page.locator('#root')).toBeHidden()
  await expect(page.locator('.print-bar')).toBeHidden()
  const pdf = await page.pdf({ preferCSSPageSize: true, path: 'test-results/output.pdf' })
  expect(pdf.toString('latin1').match(/\/Type\s*\/Page\b/g)!.length).toBeGreaterThan(3)
  await page.emulateMedia({ media: 'screen' })
  await page.keyboard.press('Escape')
  await editor(page).press('ControlOrMeta+p')
  await expect(page.getByRole('dialog', { name: '打印预览' })).toBeVisible()
  await page.getByRole('button', { name: '返回', exact: true }).click()
  await expect(page.locator('#print-preview')).toHaveCount(0)
})
