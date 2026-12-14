import { createHash } from 'node:crypto'
import { copyFileSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'

const config = JSON.parse(readFileSync(new URL('../src-tauri/tauri.conf.json', import.meta.url)))
const { version } = config
const tag = 'v' + version
const release = 'https://github.com/lin-97/hello-mark/releases/download/' + tag + '/'
const prefix = 'HelloMark_' + version
const packages = {
  'darwin-aarch64': 'HelloMark.app.tar.gz',
  'windows-x86_64': prefix + '_x64-setup.exe',
  'linux-x86_64-deb': prefix + '_amd64.deb',
  'linux-x86_64-appimage': prefix + '_amd64.AppImage',
}

export function checkTag(ref) {
  const pkg = JSON.parse(readFileSync(new URL('../package.json', import.meta.url)))
  const cargo = readFileSync(new URL('../src-tauri/Cargo.toml', import.meta.url), 'utf8')
  const rustVersion = cargo.match(/^version = "([^"]+)"/m)?.[1]
  if (!/^v\d+\.\d+\.\d+$/.test(ref) || ref !== tag || pkg.version !== version || rustVersion !== version)
    throw Error('发布标签与 package.json、Cargo.toml、tauri.conf.json 中的正式版本必须一致')
}

export function prepareRelease(input, output, ref) {
  checkTag(ref)
  const files = readdirSync(input, { recursive: true })
  function source(name) {
    const matches = files.filter((file) => basename(file) === name)
    if (matches.length !== 1) throw Error('需要且仅允许一份 ' + name)
    return join(input, matches[0])
  }

  const platforms = {}
  const assets = [prefix + '_aarch64.dmg']
  for (const [target, name] of Object.entries(packages)) {
    const signature = readFileSync(source(name + '.sig'), 'utf8').trim()
    const comment = Buffer.from(signature, 'base64').toString().split(/\r?\n/)[2]
    if (!comment?.split('\t').includes('version:' + version)) throw Error('签名版本不匹配 ' + name)
    platforms[target] = { url: release + name, signature }
    assets.push(name, name + '.sig')
  }
  mkdirSync(output)
  for (const name of assets) copyFileSync(source(name), join(output, name))
  const manifest = { version, pub_date: new Date().toISOString(), platforms }
  writeFileSync(join(output, 'latest.json'), JSON.stringify(manifest, null, 2) + '\n')
  const checksums = [...assets, 'latest.json'].sort().map((name) => {
    const digest = createHash('sha256')
      .update(readFileSync(join(output, name)))
      .digest('hex')
    return digest + '  ' + name
  })
  writeFileSync(join(output, 'SHA256SUMS.txt'), checksums.join('\n') + '\n')
}

if (import.meta.main) {
  const [, , ref, input, output] = process.argv
  if (input && output) prepareRelease(input, output, ref)
  else checkTag(ref)
}
