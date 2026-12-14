import { preview } from 'vite'
import assert from 'node:assert/strict'
import { chromium } from '@playwright/test'
const server = await preview({ configFile: false, preview: { port: 0, host: '127.0.0.1', open: false } })
const browser = await chromium.launch({
  channel: process.env.BROWSER_CHANNEL || 'chrome',
  headless: true,
})
try {
  console.log('Chrome', browser.version())
  for (const count of [19000, 180000]) {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
    page.setDefaultTimeout(5500)
    await page.goto('http://127.0.0.1:' + server.httpServer.address().port)
    await page.locator('.outline button').first().waitFor()
    const [dialog] = await Promise.all([
      page.waitForEvent('filechooser'),
      page.getByLabel('Markdown 编辑区').press('ControlOrMeta+o'),
    ])
    const data = Buffer.from(
      '# 长文\n\n' + '用中文和 English 连续编写长篇 Markdown 文档。\n\n'.repeat(count),
    )
    await dialog.setFiles({ name: '大文档.md', mimeType: 'text/markdown', buffer: data })
    await page.locator('.md-h1').filter({ hasText: '长文' }).first().waitFor()
    await page.locator('.cm-line').filter({ hasText: '用中文' }).first().click()
    await page.waitForTimeout(1200)
    const chars = () =>
      page
        .locator('footer span')
        .innerText()
        .then((value) => Number(value.replace(/\D/g, '')))
    const initial = await chars()
    assert.ok(initial > 0)
    await page.evaluate(() => {
      if (!PerformanceObserver.supportedEntryTypes.includes('longtask'))
        throw Error('Long Tasks API unavailable')
      window.trials = []
      const footer = document.querySelector('footer span')
      new MutationObserver(() => {
        const active = window.trials.at(-1)
        if (active && !active.statsMs) active.statsMs = Math.round(performance.now() - active.time)
      }).observe(footer, { childList: true, characterData: true, subtree: true })
      new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) {
          const trial = window.trials.at(-1)
          if (trial && entry.startTime > trial.time)
            trial.tasks.push([Math.round(entry.startTime - trial.time), entry.duration])
        }
      }).observe({ type: 'longtask' })
      document.addEventListener(
        'beforeinput',
        () => {
          window.trials.push({ time: performance.now(), tasks: [] })
        },
        true,
      )
    })
    for (let t = 0; t < 5; t++) {
      await page.keyboard.insertText('测')
      await page.waitForTimeout(950)
    }
    const trials = await page.evaluate(() => window.trials)
    const tasks = trials.map((t) => t.tasks)
    const statsMs = trials.map((t) => t.statsMs)
    assert.ok(statsMs.every((t) => Number.isFinite(t)))
    assert.equal(tasks.length, 5)
    assert.equal(await chars(), initial + 5)
    console.log(
      JSON.stringify({
        bytes: data.length,
        statsMs,
        trials: tasks.length,
        withLongTasks: tasks.filter((t) => t.length).length,
        tasks,
      }),
    )
    await page.close()
  }
} finally {
  await browser.close()
  await server.close()
}
