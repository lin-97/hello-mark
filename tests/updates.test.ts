import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { checkTag, prepareRelease } from '../scripts/update-manifest.mjs'

const { version } = JSON.parse(readFileSync('package.json', 'utf8'))
const tag = 'v' + version
const prefix = 'HelloMark_' + version

test('only a matching stable version can be released', () => {
  checkTag(tag)
  assert.throws(() => checkTag(tag + '-beta.1'))
  assert.throws(() => checkTag('v0.0.0'))
})

test('release requires the signed app, NSIS, DEB, AppImage and the macOS disk image', (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'hellomark-release-'))
  t.after(() => rmSync(dir, { recursive: true, force: true }))
  const input = join(dir, 'artifacts')
  const output = join(dir, 'release')
  const folder = join(input, 'HelloMark-test', 'bundle')
  mkdirSync(folder, { recursive: true })
  const targets = {
    'darwin-aarch64': 'HelloMark.app.tar.gz',
    'windows-x86_64': prefix + '_x64-setup.exe',
    'linux-x86_64-deb': prefix + '_amd64.deb',
    'linux-x86_64-appimage': prefix + '_amd64.AppImage',
  }
  const signature = Buffer.from(
    'comment\nfixture\ntrusted comment: test\tversion:' + version + '\n',
  ).toString('base64')
  writeFileSync(join(folder, prefix + '_aarch64.dmg'), 'dmg')
  for (const name of Object.values(targets)) {
    writeFileSync(join(folder, name), 'package')
    assert.throws(() => prepareRelease(input, output, tag), /\.sig/)
    writeFileSync(join(folder, name + '.sig'), signature)
  }
  const macSig = join(folder, 'HelloMark.app.tar.gz.sig')
  writeFileSync(macSig, 'bad')
  assert.throws(() => prepareRelease(input, output, tag), /签名版本/)
  writeFileSync(macSig, signature)
  prepareRelease(input, output, tag)
  const manifest = JSON.parse(readFileSync(join(output, 'latest.json'), 'utf8'))
  assert.equal(manifest.version, version)
  for (const [target, name] of Object.entries(targets)) {
    assert.deepEqual(manifest.platforms[target], {
      url: 'https://github.com/lin-97/hello-mark/releases/download/' + tag + '/' + name,
      signature,
    })
  }
  assert.match(readFileSync(join(output, 'SHA256SUMS.txt'), 'utf8'), /[a-f0-9]{64}  latest\.json/)
})
