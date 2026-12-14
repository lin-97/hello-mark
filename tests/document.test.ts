import test from 'node:test'
import assert from 'node:assert/strict'
import { analyze, decodeText, encodeText, nameOf } from '../src/document.ts'
import { splitRow, parseTable, writeTable, escapeCell, editCell } from '../src/editor/table.ts'

test('retains UTF-8 BOM, original line breaks, spaces and final newline', () => {
  for (const raw of [
    '\ufeff# 标题\r\n  中文😀\r\n',
    '\r\n\n\r\n',
    'a\nb',
    'one\rtwo',
    ' # test  \n',
    '',
    'a\r\nb\nc\r',
  ]) {
    const { text, format } = decodeText(raw)
    assert.equal(encodeText(text, format), raw)
  }
})
test('outline excludes fenced headings and keeps UTF-16 positions', () => {
  const text = '# 示例😀\n~~~\n# ignored\n~~~\n## 编辑器\n'
  assert.deepEqual(analyze(text).headings, [
    { level: 1, title: '示例😀', from: 0 },
    { level: 2, title: '编辑器', from: text.indexOf('##') },
  ])
  assert.equal(nameOf('C:\\目录\\笔记.md'), '笔记.md')
})
test('GFM table edits preserve escaped delimiters and alignment', () => {
  const raw = '| id | value |\n| :--- | ---: |\n| 1 | a\\|b |'
  assert.equal(writeTable(parseTable(raw)), raw)
  assert.deepEqual(splitRow('a | | c'), ['a', '', 'c'])
  assert.equal(escapeCell('a|b\nc'), 'a\\|b c')
})

test('cell changes touch only the value and keep noncanonical spacing', () => {
  const raw = '|  a\\|b  |  old   | end  |'
  const { from, to, insert } = editCell(raw, 1, ['a\\|b', '改写', 'end'])
  assert.equal(raw.slice(0, from) + insert + raw.slice(to), '|  a\\|b  |  改写   | end  |')
  assert.deepEqual(editCell('first | second', 1, ['first', 'new']), { from: 8, to: 14, insert: 'new' })
})
