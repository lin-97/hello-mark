import { test, expect, type Page } from '@playwright/test'
import { readFile } from 'node:fs/promises'
import { resolve } from 'node:path'

test.beforeEach(async ({ page }) => {
  page.on('pageerror', (err) => {
    throw err
  })
  await page.goto('/')
  await expect(page.locator('.cm-placeholder')).toBeVisible()
})
const editor = (page: Page) => page.getByLabel('Markdown 编辑区')
async function saved(page: Page) {
  const d = page.waitForEvent('download')
  await editor(page).press('ControlOrMeta+s')
  return readFile(await (await d).path(), 'utf8')
}
async function paste(page: Page) {
  await editor(page).evaluate((el) => {
    const data = new DataTransfer()
    data.setData(
      'text/html',
      '<h2>新内容</h2><ol><li>条目</li></ol><p><a href="https://example.org">原文</a></p><table><tr><th>姓名</th><th>值</th></tr><tr><td>张三</td><td>42</td></tr></table>',
    )
    data.setData('text/plain', '纯文本')
    el.dispatchEvent(
      new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: data }),
    )
  })
}
test('web paste converts headings, links, lists and tables except in source mode', async ({ page }) => {
  await paste(page)
  await expect(page.locator('.md-h2')).toContainText('新内容')
  await expect(page.locator('table td')).toHaveCount(2)
  const data = await saved(page)
  expect(data).toContain('## 新内容')
  expect(data).toMatch(/1\.\s+条目/)
  expect(data).toContain('[原文](https://example.org)')
  expect(data).toContain('| 张三 | 42 |')
  await editor(page).press('ControlOrMeta+/')
  await editor(page).press('ControlOrMeta+a')
  await paste(page)
  expect(await saved(page)).toBe('纯文本')
})
test('inline TOC follows edits, links select duplicate headings and navigate back', async ({ page }) => {
  const original =
    '[TOC]\n\n[第二章](#章节-1)\n\n## 章节\n\n' + '正文\n\n'.repeat(60) + '## 章节\n\n末行'
  await page.keyboard.insertText(original)
  await editor(page).press('ControlOrMeta+Home')
  await expect(page.locator('.md-toc button')).toHaveCount(3)
  const key = process.platform === 'darwin' ? 'Meta' : 'Control'
  await page
    .locator('.md-link')
    .first()
    .click({ modifiers: [key] })
  await expect(page.getByText('末行', { exact: true })).toBeInViewport()
  await page.getByRole('button', { name: '后退' }).click()
  await expect(page.locator('.md-toc')).toBeInViewport()
  await page.locator('.md-toc button').last().click()
  await page.keyboard.press('End')
  await page.keyboard.insertText('二')
  await editor(page).press('ControlOrMeta+Home')
  await expect(page.locator('.md-toc button').last()).toContainText('章节二')
  expect(await saved(page)).toBe(original.replace('章节\n\n末行', '章节二\n\n末行'))
})
test('relative workspace file links resolve Chinese anchors', async ({ page }) => {
  const dialog = page.waitForEvent('filechooser')
  await page.getByRole('button', { name: '打开文件夹', exact: true }).click()
  await (await dialog).setFiles(resolve('tests/fixtures/workspace'))
  await page.locator('.file-row').filter({ hasText: '渲染引擎.md' }).click()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
  await editor(page).press('ControlOrMeta+Home')
  await page.keyboard.insertText('[跳转](系统架构.md#编辑区)\n\n')
  await page
    .locator('[data-href="系统架构.md#编辑区"]')
    .first()
    .click({ modifiers: [process.platform === 'darwin' ? 'Meta' : 'Control'] })
  await page.getByRole('button', { name: '放弃更改' }).click()
  await expect(page).toHaveTitle('系统架构.md — HelloMark')
  await expect(page.locator('.md-h2').first()).toContainText('编辑区')
  await expect(page.locator('.outline button').first()).toBeVisible()
  await editor(page).press('End')
  await page.keyboard.insertText('测试')
  await expect(page.locator('.md-h2').first()).toContainText('编辑区测试')
})
test('format keyboard, contextual list, insertion and image drop preserve Markdown', async ({
  page,
}) => {
  await page.keyboard.insertText('项目')
  await editor(page).press('ControlOrMeta+2')
  await expect(page.locator('.md-h2')).toContainText('项目')
  await page.locator('.md-h2').click({ button: 'right' })
  await page.getByRole('menuitem', { name: /任务列表/ }).click()
  expect(await saved(page)).toBe('- [ ] 项目')
  await editor(page).press('ControlOrMeta+Alt+t')
  await expect(page.locator('table td')).toHaveCount(2)
  await editor(page).evaluate((el) => {
    const transfer = new DataTransfer()
    transfer.items.add(new File([new Uint8Array([2, 4, 8])], '拖入.png', { type: 'image/png' }))
    el.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: transfer }))
  })
  await expect(page.locator('.md-picture')).toHaveCount(1)
  expect(await saved(page)).toContain('![拖入.png](data:image/png;base64,AgQI)')
})

test('desktop workspace operations and cross-directory Save As migrate real image nodes once', async ({
  page,
}) => {
  const doc =
    '# 示例\n\n![图](assets/a.png)\n\n![同图](assets/a.png)\n\n`![示例](assets/a.png)`\n\n[官网](https://example.org)'
  await page.addInitScript((text) => {
    const calls: string[] = []
    let path = '/书架/草稿.md'
    Object.assign(window, {
      isTauri: true,
      calls,
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (cmd: string, args: any, options: any) => {
          if (cmd === 'take_open_file' || cmd === 'plugin:updater|check') return null
          if (cmd === 'plugin:dialog|open') return '/书架'
          if (cmd === 'plugin:dialog|save') return '/交付/文档.md'
          if (cmd === 'list_folder')
            return [{ name: path.split('/').at(-1), id: path, directory: false }]
          if (cmd === 'read_document') return new TextEncoder().encode('a'.repeat(64) + text).buffer
          if (cmd === 'read_image') return new Uint8Array([1, 2, 3]).buffer
          if (cmd === 'save_image') {
            calls.push(decodeURIComponent(options.headers['x-document']))
            return 'assets/新图.png'
          }
          if (cmd === 'open_url') calls.push(args.url)
          if (cmd === 'workspace_edit') {
            calls.push(args.action + ':' + args.name)
            if (args.action === 'rename') path = '/书架/' + args.name
            return path
          }
          if (cmd === 'save_document') {
            calls.push(args.text)
            return 'revision'
          }
          return 1
        },
      },
    })
  }, doc)
  await page.reload()
  await page.getByRole('button', { name: '打开文件夹', exact: true }).click()
  await expect(page.locator('.md-h1')).toHaveText('示例')
  await page.locator('.file-row').first().click({ button: 'right' })
  await page.getByRole('menuitem', { name: '重命名' }).click()
  await page.getByLabel('名称', { exact: true }).fill('改名.md')
  await page.getByRole('button', { name: '确定' }).click()
  await expect(page).toHaveTitle('改名.md — HelloMark')
  await page
    .locator('.md-link')
    .first()
    .click({ modifiers: [process.platform === 'darwin' ? 'Meta' : 'Control'] })
  await editor(page).press('ControlOrMeta+Shift+s')
  await expect
    .poll(() => page.evaluate(() => (window as any).calls))
    .toEqual([
      'rename:改名.md',
      'https://example.org',
      '/交付/文档.md',
      doc.replace('a.png', '新图.png').replace('a.png', '新图.png'),
    ])
})
