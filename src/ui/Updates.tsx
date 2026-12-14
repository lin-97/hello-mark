import { useEffect, useState } from 'react'
import { check, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import { version } from '../../package.json'
import { desktop } from '../files'
import './updates.css'

type Stage =
  'idle' | 'checking' | 'latest' | 'available' | 'downloading' | 'ready' | 'installing' | 'installed'

export const useUpdates = desktop ? useDesktopUpdates : () => null

function useDesktopUpdates(dirty: boolean) {
  const [automatic, setAutomatic] = useState(() => localStorage.getItem('checkUpdates') !== 'off')
  const [stage, setStage] = useState<Stage>('idle')
  const [update, setUpdate] = useState<Update | null>(null)
  const [progress, setProgress] = useState<number>()
  const [error, setError] = useState('')

  async function checkNow() {
    if (update || stage === 'checking') return
    setError('')
    setStage('checking')
    try {
      const found = await check({ timeout: 15000 })
      setUpdate(found)
      setStage(found ? 'available' : 'latest')
    } catch {
      setStage('idle')
      setError('无法获取 GitHub 更新清单，请稍后检查。')
    }
  }

  useEffect(() => {
    if (automatic) void checkNow()
  }, [])
  useEffect(
    () => () => {
      void update?.close()
    },
    [update],
  )

  async function download() {
    if (!update) return
    setError('')
    setStage('downloading')
    setProgress(undefined)
    let received = 0
    let size: number | undefined
    try {
      await update.download(
        (event) => {
          if (event.event === 'Started') size = event.data.contentLength
          if (event.event === 'Progress' && size) {
            received += event.data.chunkLength
            setProgress(Math.floor((received / size) * 100))
          }
        },
        { timeout: 300000 },
      )
      setStage('ready')
    } catch {
      setStage('available')
      setError('更新包下载或签名验证失败，未安装。')
    }
  }

  async function install() {
    if (!update || dirty || stage !== 'ready') return
    setError('')
    setStage('installing')
    try {
      await update.install({ restartAfterInstall: true })
    } catch {
      setStage('ready')
      setError('安装未完成，请检查安装权限。')
      return
    }
    // On Windows the installer takes over and exits this process.
    setStage('installed')
    await relaunch().catch(() => setError('已安装更新，请手动重启 HelloMark。'))
  }

  const installing = stage === 'installing'
  const panel = (
    <section className="updates" aria-label="软件更新">
      <div className="update-row">
        <div aria-live="polite">
          <strong>HelloMark {version}</strong>
          {stage === 'latest' && <span>已是最新版本</span>}
          {update && <span>新版本 {update.version}</span>}
        </div>
        {!update && (
          <button disabled={stage === 'checking'} onClick={checkNow}>
            {stage === 'checking' ? '正在检查…' : '检查更新'}
          </button>
        )}
        {stage === 'available' && <button onClick={download}>下载更新</button>}
        {stage === 'downloading' && <progress aria-label="正在下载更新" max={100} value={progress} />}
        {(stage === 'ready' || installing) && (
          <button disabled={dirty || installing} onClick={install}>
            {installing ? '正在安装…' : '安装并重启'}
          </button>
        )}
      </div>
      {update?.body && <div className="update-notes">{update.body}</div>}
      {stage === 'ready' && dirty && <span>请先保存当前文档，再安装更新。</span>}
      {error && <span role="status">{error}</span>}
    </section>
  )
  const preference = (
    <label className="update-preference">
      <input
        type="checkbox"
        checked={automatic}
        onChange={(event) => {
          const enabled = event.target.checked
          setAutomatic(enabled)
          localStorage.setItem('checkUpdates', enabled ? 'on' : 'off')
        }}
      />
      启动时自动检查更新
    </label>
  )
  const availableVersion = stage === 'installed' ? undefined : update?.version
  return { panel, preference, checkNow, installing, availableVersion }
}
