import { preview } from 'vite'
import assert from 'node:assert/strict'
import { mkdtemp, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { chromium } from '@playwright/test'

const server = await preview({ configFile: false, preview: { port: 0, host: '127.0.0.1', open: false } })
const browser = await chromium.launch({
  channel: process.env.BROWSER_CHANNEL || 'chrome',
  headless: true,
})
const directory = await mkdtemp(join(tmpdir(), 'hellomark-perf-'))
const image = (await readFile('docs/editor.png')).toString('base64')
const fixtures = {
  short: '用中文和 English 连续编写长篇 Markdown 文档。\n\n'.repeat(19000),
  long: '用中文和 English 连续编写长篇 Markdown 文档。\n\n'.repeat(180000),
  headings: '## 章节\n\n正文\n\n'.repeat(20000),
  table:
    '| ID | 项目 | 内容 | 状态 | 备注 |\n|--|--|--|--|--|\n' +
    '| 01 | Test | 详情 | 通过 | 备注 |\n'.repeat(1000),
  code: '```ts\n' + 'const abc = f(1024) // 变量\n'.repeat(5000) + '```\n',
  pictures: ('![截图](data:image/png;base64,' + image + ')\n\n').repeat(15),
}
try {
  console.log('Chrome', browser.version())
  for (const [name, body] of Object.entries(fixtures)) {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
    page.setDefaultTimeout(10000)
    await page.goto('http://127.0.0.1:' + server.httpServer.address().port)
    await page.locator('.cm-placeholder').waitFor()
    // A buffer passed to setFiles is base64-decoded on the page by Playwright.
    // Pass a real path and time only work after the file input fires change.
    const path = join(directory, name + '.md')
    const data = Buffer.from('# 测评\n\n输入处\n\n' + body)
    await writeFile(path, data)
    await page.evaluate(() => {
      const click = HTMLInputElement.prototype.click
      HTMLInputElement.prototype.click = function () {
        this.addEventListener(
          'change',
          () => {
            window.start = performance.now()
          },
          { capture: true, once: true },
        )
        click.call(this)
      }
      window.tasks = []
      new PerformanceObserver((list) => {
        for (const task of list.getEntries())
          if (task.startTime >= window.start)
            window.tasks.push({
              start: task.startTime,
              duration: Math.round(task.duration),
            })
      }).observe({ type: 'longtask' })
      new MutationObserver((_, observer) => {
        if (
          document.querySelector('.md-h1') &&
          document.activeElement?.classList.contains('cm-content')
        ) {
          window.ready = performance.now()
          observer.disconnect()
        }
      }).observe(document.querySelector('.editor-area'), { childList: true, subtree: true })
    })
    const [dialog] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.getByLabel('Markdown 编辑区').press('ControlOrMeta+o'),
    ])
    await dialog.setFiles(path)
    await page.waitForFunction(() => window.ready)
    if (name === 'code') await page.locator('.md-numbered .syntax-keyword').first().waitFor()
    if (name === 'pictures') await page.locator('img.md-picture').first().waitFor()
    if (name === 'table') await page.locator('.table-widget td[aria-colindex]').first().click()
    else await page.locator('.cm-line').filter({ hasText: '输入处' }).first().click()
    await page.waitForTimeout(1000)
    const chars = () =>
      page
        .locator('footer span')
        .innerText()
        .then((value) => Number(value.replace(/\D/g, '')))
    const initial = await chars()
    assert.ok(initial > 0)
    const nodes = await page.locator('.cm-editor *').count()
    assert.ok(nodes < 1500, name + ' created ' + nodes + ' elements')
    if (name === 'table') assert.equal(await page.locator('.table-widget input').count(), 1)
    await page.evaluate(() => {
      window.samples = []
      window.typing = performance.now()
      new MutationObserver(() => {
        window.statsMs = Math.round(performance.now() - window.lastInput)
      }).observe(document.querySelector('footer span'), {
        childList: true,
        characterData: true,
        subtree: true,
      })
      document.addEventListener(
        'beforeinput',
        () => {
          const start = (window.lastInput = performance.now())
          requestAnimationFrame(() =>
            setTimeout(() => window.samples.push(performance.now() - start), 0),
          )
        },
        true,
      )
    })
    for (let t = 0; t < 100; t++) {
      await page.keyboard.insertText('测')
      await page.waitForTimeout(25)
    }
    await page.waitForTimeout(950)
    const result = await page.evaluate(() => {
      const { start, ready, samples, statsMs, tasks, typing } = window
      samples.sort((a, b) => a - b)
      return {
        readyMs: Math.round(ready - start),
        openTasks: tasks.filter((t) => t.start < typing).map((t) => t.duration),
        trials: samples.length,
        frameP95: Math.round(samples[Math.ceil(samples.length * 0.95) - 1]),
        statsMs,
        typingTasks: tasks.filter((t) => t.start >= typing).map((t) => t.duration),
      }
    })
    console.log(JSON.stringify({ name, bytes: data.length, nodes, ...result }))
    assert.equal(result.trials, 100)
    assert.ok(Number.isFinite(result.statsMs))
    assert.equal(await chars(), initial + 100)
    assert.ok(result.frameP95 <= 32, name + ' input-to-frame p95 exceeded 32 ms')
    assert.deepEqual(result.typingTasks, [], name + ' long tasks during typing')
    await page.close()
  }
} finally {
  await browser.close()
  await server.close()
  await rm(directory, { recursive: true, force: true })
}
