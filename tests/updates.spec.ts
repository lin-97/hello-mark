import { test, expect, type Page } from '@playwright/test'

async function openDesktop(page: Page, result: 'available' | 'latest' | 'offline' | 'invalid') {
  await page.addInitScript((mode) => {
    const calls: string[] = []
    Object.assign(window, {
      isTauri: true,
      calls,
      __TAURI_INTERNALS__: {
        metadata: { currentWindow: { label: 'main' } },
        transformCallback: () => 1,
        unregisterCallback: () => {},
        invoke: async (cmd: string, args: { onEvent: { onmessage: (data: unknown) => void } }) => {
          calls.push(cmd)
          if (cmd === 'take_open_file') return null
          if (cmd === 'plugin:updater|check') {
            if (mode === 'latest') return null
            if (mode === 'offline') throw Error('offline')
            return { rid: 21, version: '1.2.0', body: '优化长文输入和表格编辑。' }
          }
          if (cmd === 'plugin:updater|download') {
            args.onEvent.onmessage({ event: 'Started', data: { contentLength: 1024 } })
            args.onEvent.onmessage({ event: 'Progress', data: { chunkLength: 512 } })
            if (mode === 'invalid') throw Error('invalid signature')
            await new Promise<void>((resolve) => Object.assign(window, { finishDownload: resolve }))
            args.onEvent.onmessage({ event: 'Finished' })
            return 22
          }
          return 1
        },
      },
    })
  }, result)
  await page.goto('/')
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
}

const calls = (page: Page) => page.evaluate(() => (window as Window & { calls: string[] }).calls)

test('desktop downloads in the background but only restarts on confirmation with a clean document', async ({
  page,
}) => {
  await openDesktop(page, 'available')
  const settings = page.getByRole('button', { name: /设置/ })
  await expect(settings).toContainText('有新版本')
  await settings.click()
  await expect(page.getByText('新版本 1.2.0')).toBeVisible()
  await page.screenshot({ path: 'test-results/desktop-updates.png' })
  await page.getByText('下载更新').click()
  await expect(page.getByRole('progressbar')).toHaveJSProperty('value', 50)
  await page.getByText('完成', { exact: true }).click()
  await page.getByLabel('Markdown 编辑区').focus()
  await page.keyboard.insertText('未保存')
  await page.evaluate(() => (window as Window & { finishDownload: () => void }).finishDownload())
  await settings.click()
  const install = page.getByText('安装并重启')
  await expect(install).toBeDisabled()
  expect(await calls(page)).not.toContain('plugin:updater|install')
  await page.getByText('完成', { exact: true }).click()
  await page.getByLabel('Markdown 编辑区').press('ControlOrMeta+z')
  await settings.click()
  await install.click()
  await expect.poll(() => calls(page)).toContain('plugin:process|restart')
  expect((await calls(page)).filter((cmd) => /updater|process/.test(cmd))).toEqual([
    'plugin:updater|check',
    'plugin:updater|download',
    'plugin:updater|install',
    'plugin:process|restart',
  ])
})

test('automatic check can be turned off and manual check stays available', async ({ page }) => {
  await openDesktop(page, 'latest')
  await page.getByRole('button', { name: /设置/ }).click()
  await expect(page.getByText('已是最新版本')).toBeVisible()
  await page.getByLabel('启动时自动检查更新').uncheck()
  await page.reload()
  await expect(page.locator('.md-h1')).toHaveText('渲染引擎')
  expect(await calls(page)).not.toContain('plugin:updater|check')
  await page.getByRole('button', { name: '更多' }).click()
  await page.getByRole('menuitem', { name: '检查更新…' }).click()
  await expect(page.getByText('已是最新版本')).toBeVisible()
})

test('failed checks stay quiet during editing', async ({ page }) => {
  await openDesktop(page, 'offline')
  await expect(page.getByRole('dialog')).toHaveCount(0)
  await page.getByRole('button', { name: /设置/ }).click()
  await expect(page.getByText(/无法获取 GitHub/)).toBeVisible()
})

test('an invalid download cannot be installed', async ({ page }) => {
  await openDesktop(page, 'invalid')
  await page.getByRole('button', { name: /设置/ }).click()
  await page.getByText('下载更新').click()
  await expect(page.getByText(/签名验证失败/)).toBeVisible()
  await expect(page.getByText('安装并重启')).toHaveCount(0)
  expect(await calls(page)).not.toContain('plugin:updater|install')
})

test('browser preview does not expose the updater', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: /设置/ }).click()
  await expect(page.getByLabel('软件更新')).toHaveCount(0)
})
