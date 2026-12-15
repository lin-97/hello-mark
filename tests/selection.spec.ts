import { expect, test, type Page } from '@playwright/test'

async function open(page: Page, text: string) {
  await page.goto('/')
  const chooser = page.waitForEvent('filechooser')
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+o')
  await (
    await chooser
  ).setFiles({
    name: '选区.md',
    mimeType: 'text/markdown',
    buffer: Buffer.from(text),
  })
  await expect(page).toHaveTitle('选区.md — HelloMark')
}

// Aim at real glyphs, independently of CodeMirror's coordinate mapping.
async function point(page: Page, text: string, offset: number) {
  return page.locator('.cm-content').evaluate(
    (root, { text, offset }) => {
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
      for (let node; (node = walker.nextNode());) {
        const start = node.textContent!.indexOf(text)
        if (start < 0) continue
        const range = document.createRange()
        range.setStart(node, start + offset)
        range.setEnd(node, start + offset + 1)
        const box = range.getBoundingClientRect()
        return { x: Math.round(box.left + 1), y: Math.round(box.top + box.height / 2) }
      }
      throw Error('Missing text: ' + text)
    },
    { text, offset },
  )
}

type Point = { x: number; y: number }
async function drag(page: Page, start: Point, end: Point) {
  await page.mouse.move(start.x, start.y)
  await page.mouse.down()
  await page.mouse.move(end.x, end.y, { steps: 6 })
  await page.mouse.up()
}

const target = '甲乙丙丁戊己庚辛壬癸'
const link = '[链接文字](https://example.org/' + 'long-url/'.repeat(15) + ')'

test('select and copy at the pointed line after a TOC, multiple fences and a table', async ({
  page,
  context,
}) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  const blocks = '[TOC]\n\n' + '```js\nconst n = 3\n```\n\n'.repeat(3) + '|a|b|\n|---|---|\n|1|2|'
  await open(page, '# 标题\n\n' + blocks + '\n\n' + target + '\n\n下一段\n\n最后一段')
  await expect(page.locator('.md-toc')).toBeVisible()
  await expect(page.locator('.code-widget')).toHaveCount(3)
  await expect(page.locator('.table-widget')).toBeVisible()
  await drag(page, await point(page, target, 2), await point(page, target, 8))
  expect(await page.evaluate(() => window.getSelection()?.toString())).toBe('丙丁戊己庚辛')
  await page.keyboard.press('ControlOrMeta+c')
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('丙丁戊己庚辛')
})

test('dragging across a long link and clicking its label keep the URL hidden', async ({ page }) => {
  await open(page, '引言\n\n段落开始' + link + '后边末尾')
  const anchor = page.locator('.md-link')
  await expect(anchor).toHaveText('链接文字')
  const end = await point(page, '后边末尾', 3)
  await drag(page, await point(page, '段落开始', 2), end)
  expect(await page.evaluate(() => window.getSelection()?.toString())).toBe('开始链接文字后边末')
  expect(await point(page, '后边末尾', 3)).toEqual(end)
  await page.keyboard.press('ArrowRight')
  await anchor.click()
  await expect(anchor).toHaveText('链接文字')
  expect(await point(page, '后边末尾', 3)).toEqual(end)
  await page.keyboard.press('ControlOrMeta+/')
  await expect(page.locator('.cm-content')).toContainText(link)
})

test('clicking inside a formatted heading puts the caret on the target character', async ({ page }) => {
  await open(page, '开头\n\n## hello **world** today')
  const heading = page.locator('.md-h2')
  await expect(heading).toHaveText('hello world today')
  const target = await point(page, 'world', 2)
  await page.mouse.click(target.x, target.y)
  const caret = await page.evaluate(() => {
    const box = getSelection()!.getRangeAt(0).getBoundingClientRect()
    return { x: box.left, y: box.top + box.height / 2 }
  })
  expect(Math.abs(caret.x - target.x)).toBeLessThan(2)
  expect(Math.abs(caret.y - target.y)).toBeLessThan(2)
  await page.keyboard.insertText('插入')
  await expect(heading).toHaveText('hello wo插入rld today')
  await page.keyboard.press('ControlOrMeta+/')
  await expect(page.locator('.cm-content')).toContainText('## hello **wo插入rld** today')
})

for (const reverse of [false, true]) {
  test(`click then drag ${reverse ? 'backward' : 'forward'} over world copies only the visible word`, async ({
    page,
    context,
  }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write'])
    await open(page, '开头\n\nhello **world** today')
    const bold = page.locator('.md-StrongEmphasis')
    await expect(bold).toHaveText('world')
    const box = (await bold.boundingBox())!
    const y = Math.round(box.y + box.height / 2)
    const left = Math.round(box.x) - 1
    const right = Math.round(box.x + box.width) + 1
    await page.mouse.click(Math.round(box.x + box.width / 2), y)
    await expect(bold).toHaveText('world')
    await page.mouse.move(reverse ? right : left, y)
    await page.mouse.down()
    await page.mouse.move(reverse ? left : right, y, { steps: 6 })
    await expect(bold).toHaveText('world')
    await page.mouse.up()
    await expect(bold).toHaveText('world')
    expect(await page.evaluate(() => getSelection()?.toString())).toBe('world')
    await page.keyboard.press('ControlOrMeta+c')
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('world')
    await page.keyboard.insertText('earth')
    await expect(bold).toHaveText('earth')
    await page.keyboard.press('ControlOrMeta+/')
    await expect(page.locator('.cm-content')).toContainText('hello **earth** today')
  })
}

test('backward selection in bold text stays under the mouse and can be replaced', async ({ page }) => {
  await open(page, '开头\n\n正文**' + target + '**后续')
  await expect(page.locator('.md-StrongEmphasis')).toHaveText(target)
  const end = await point(page, target, 2)
  await drag(page, await point(page, target, 8), end)
  expect(await point(page, target, 2)).toEqual(end)
  expect(await page.evaluate(() => window.getSelection()?.toString())).toBe('丙丁戊己庚辛')
  await page.keyboard.insertText('替换')
  await expect(page.locator('.md-StrongEmphasis')).toContainText('甲乙替换壬癸')
})

test('highlighted code supports native drag copy and click-to-edit at the pointed column', async ({
  page,
  context,
}) => {
  await context.grantPermissions(['clipboard-read', 'clipboard-write'])
  await open(page, '开头\n\n```js\nconst hello = "world";\n\nconst n = 2\n```\n\n后续内容')
  await expect(page.locator('.code-widget .syntax-string')).toHaveText('"world"')
  const below = await point(page, '后续内容', 2)
  const start = await point(page, 'world', 2)
  await drag(page, start, await point(page, 'world', 4))
  await expect(page.locator('.code-widget')).toBeVisible()
  expect(await page.evaluate(() => getSelection()?.toString())).toBe('rl')
  await page.keyboard.press('ControlOrMeta+c')
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('rl')
  const target = await point(page, 'world', 1)
  await page.mouse.click(target.x, target.y)
  await expect(page.locator('.md-code-line .syntax-string')).toBeVisible()
  expect(await point(page, 'world', 1)).toEqual(target)
  expect(await point(page, '后续内容', 2)).toEqual(below)
  await page.keyboard.insertText('X')
  await expect(page.locator('.md-code-line .syntax-string')).toHaveText('"wXorld"')
})

test('dragging across a code block after scrolling preserves the end position', async ({ page }) => {
  const fence = '```js\nconst n = 3\n```'
  await open(page, '前文\n\n'.repeat(100) + '前段内容\n\n' + fence + '\n\n后段内容\n\n下一段')
  await page.locator('.cm-scroller').evaluate((el) => (el.scrollTop = el.scrollHeight))
  await expect(page.locator('.code-widget')).toBeInViewport()
  const end = await point(page, '后段内容', 2)
  await drag(page, await point(page, '前段内容', 1), end)
  await expect(page.locator('.code-widget')).toBeVisible()
  expect(await point(page, '后段内容', 2)).toEqual(end)
  expect(await page.evaluate(() => window.getSelection()?.toString())).toMatch(/^段内容[\s\S]*后段$/)
})
