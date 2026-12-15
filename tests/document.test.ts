import test from 'node:test'
import assert from 'node:assert/strict'
import { DocumentIndex, decodeText, encodeText, nameOf } from '../src/document.ts'
import { analysisInput } from '../src/analysis.ts'
import { ChangeSet, Text } from '@codemirror/state'
import {
  splitRow,
  parseTable,
  writeTable,
  escapeCell,
  editCell,
  renderCell,
} from '../src/editor/table.ts'

test('retains UTF-8 BOM, original line breaks, spaces and final newline', () => {
  for (const raw of [
    '\ufeff# 标题\r\n  中文😀\r\n',
    '\r\n\n\r\n',
    'a\nb',
    'one\rtwo',
    ' # test  \n',
    '',
    'a\r\nb\nc\r',
    '\nfirst\r\nsecond\n',
    'first\r\r\nlast\r',
    'first\r\nsecond\nlast\r\n',
  ]) {
    const { text, format } = decodeText(raw)
    assert.equal(text, raw.replace(/^\ufeff/, '').replace(/\r\n?/g, '\n'))
    assert.equal(encodeText(text, format), raw)
  }
})
test('outline excludes fenced headings and keeps UTF-16 positions', () => {
  const text = '# 示例😀\n~~~\n# ignored\n~~~\n## 编辑器\n'
  assert.deepEqual(new DocumentIndex(text).result().headings, [
    { level: 1, title: '示例😀', from: 0 },
    { level: 2, title: '编辑器', from: text.indexOf('##') },
  ])
  assert.equal(nameOf('C:\\目录\\笔记.md'), '笔记.md')
})
test('embedded images do not inflate word counts or outline titles', () => {
  const image = '![图片](data:image/png;base64,AAAA)'
  const text = '# 标题' + image
  const index = new DocumentIndex(text)
  assert.deepEqual(index.result(), { headings: [{ level: 1, title: '标题', from: 0 }], chars: 2 })
  index.update([{ from: 0, before: text, after: '正文' }])
  assert.equal(index.result().chars, 2)
})
test('GFM table edits preserve escaped delimiters and alignment', () => {
  const raw = '| id | value |\n| :--- | ---: |\n| 1 | a\\|b |'
  assert.equal(writeTable(parseTable(raw)), raw)
  assert.deepEqual(splitRow('a | | c'), ['a', '', 'c'])
  assert.equal(escapeCell('a|b\nc'), 'a\\|b c')
})

test('table cells render inline Markdown without raw HTML', () => {
  assert.equal(renderCell('`number`'), '<code>number</code>')
  assert.match(renderCell('对象引用，也可以是 `null`'), /对象引用，也可以是 <code>null<\/code>/)
  assert.equal(renderCell('<script>x</script>'), '&lt;script&gt;x&lt;/script&gt;')
})

test('cell changes touch only the value and keep noncanonical spacing', () => {
  const raw = '|  a\\|b  |  old   | end  |'
  const { from, to, insert } = editCell(raw, 1, ['a\\|b', '改写', 'end'])
  assert.equal(raw.slice(0, from) + insert + raw.slice(to), '|  a\\|b  |  改写   | end  |')
  assert.deepEqual(editCell('first | second', 1, ['first', 'new']), { from: 8, to: 14, insert: 'new' })
})

test('a short edit in a large document sends only its affected line', () => {
  const doc = Text.of(['# 开头', ...Array(6000).fill('内容'), '## 结语'])
  const line = doc.line(2000)
  const first = ChangeSet.of({ from: line.from, insert: '🙂' }, doc.length)
  const second = ChangeSet.of({ from: line.to + 2, insert: '文字' }, first.newLength)
  const after = second.apply(first.apply(doc))
  const diff = analysisInput(doc, after, first.composeDesc(second))
  assert.deepEqual(diff, { edits: [{ from: line.from, before: '内容', after: '🙂内容文字' }] })
  const index = new DocumentIndex(doc.toString())
  index.update(diff.edits)
  assert.deepEqual(index.result(), new DocumentIndex(after.toString()).result())
})

test('batched edits, fence changes, line merges and undo match a full scan', () => {
  const original = Text.of([
    '# 目录',
    '~~~js',
    '## 示例',
    '~~~',
    '',
    '## 开始',
    '正文',
    '### 细节',
    '尾行',
  ])
  const edits = [
    [{ from: original.line(4).from, to: original.line(4).to }],
    [{ from: original.line(2).from, to: original.line(2).to, insert: '正文' }],
    [
      { from: 0, insert: '引言\n' },
      { from: original.line(6).from, insert: '#' },
      { from: original.length, insert: '\n## 完成' },
    ],
    [{ from: original.line(5).from, to: original.line(7).to, insert: '\n### 🙂\n' }],
    [{ from: original.line(6).to, to: original.line(8).from }],
  ]
  for (const edit of edits) {
    const index = new DocumentIndex(original.toString())
    const changes = ChangeSet.of(edit, original.length)
    const after = changes.apply(original)
    const diff = analysisInput(original, after, changes)
    assert.ok('edits' in diff)
    index.update(diff.edits)
    assert.deepEqual(index.result(), new DocumentIndex(after.toString()).result())
    const undo = analysisInput(after, original, changes.invert(original))
    assert.ok('edits' in undo)
    index.update(undo.edits)
    assert.deepEqual(index.result(), new DocumentIndex(original.toString()).result())
  }
})
