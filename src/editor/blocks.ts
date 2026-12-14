import { EditorView } from '@codemirror/view'
import { isolateHistory } from '@codemirror/commands'
import { mac, mod } from '../files'

const blocks = [
  ...Array.from({ length: 6 }, (_, n) => ['标题 ' + (n + 1), String(n + 1), '#'.repeat(n + 1) + ' ']),
  ['正文', '0', ''],
  ['引用', 'Shift-.', '> '],
  ['无序列表', 'Shift-8', '- '],
  ['有序列表', 'Shift-7', '1. '],
  ['任务列表', 'Shift-9', '- [ ] '],
  ['代码块', 'Shift-c', 'code'],
  ['插入表格', 'Alt-t', 'table'],
  ['插入目录', 'Alt-o', 'toc'],
]
export function applyBlock(view: EditorView, prefix: string) {
  const {
    doc,
    selection: { main: s },
  } = view.state
  const first = doc.lineAt(s.from)
  const last = doc.lineAt(s.to > s.from && doc.lineAt(s.to).from === s.to ? s.to - 1 : s.to)
  const body = doc.sliceString(first.from, last.to)
  let from = first.from,
    to = last.to,
    insert = '',
    anchor = 0,
    head = 0
  if (prefix === 'table' || prefix === 'toc') {
    from = to = last.to
    const before = last.length ? '\n\n' : ''
    insert = before + (prefix === 'table' ? '| 列一 | 列二 |\n| --- | --- |\n|  |  |' : '[TOC]') + '\n\n'
    anchor = head = from + insert.length
  } else if (prefix === 'code') {
    const fence = '`'.repeat(Math.max(3, ...Array.from(body.matchAll(/^`+/gm), (m) => m[0].length + 1)))
    insert = fence + '\n' + body + '\n' + fence
    anchor = head = from + fence.length + 1
  } else {
    const lines = body.split('\n')
    const remove =
      prefix && lines.every((l) => (prefix === '1. ' ? /^\d+\. /.test(l) : l.startsWith(prefix)))
    insert = lines
      .map((line, i) => {
        const plain = line.replace(/^(?:#{1,6} |> |(?:[-+*] |\d+\. )(?:\[[ xX]\] )?)/, '')
        return (remove ? '' : prefix === '1. ' ? i + 1 + '. ' : prefix) + plain
      })
      .join('\n')
    head = from + insert.length
    anchor = s.empty ? head : from
  }
  view.dispatch({
    changes: { from, to, insert },
    selection: { anchor, head },
    annotations: isolateHistory.of('full'),
    scrollIntoView: true,
  })
  view.focus()
  return true
}
export const blockKeys = blocks.map(([, key, op]) => ({
  key: 'Mod-' + key,
  run: (view: EditorView) => applyBlock(view, op),
}))
export function blockMenu(view: () => EditorView) {
  return blocks.map(([name, key, op]) => ({
    name,
    shortcut:
      mod +
      key
        .toUpperCase()
        .replace('SHIFT-', mac ? '⇧' : 'Shift+')
        .replace('ALT-', mac ? '⌥' : 'Alt+'),
    run: () => applyBlock(view(), op),
  }))
}
