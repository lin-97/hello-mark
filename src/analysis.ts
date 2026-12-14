import type { Text, ChangeDesc } from '@codemirror/state'
import type { LineEdit } from './document'

export type AnalysisInput = { text: string } | { edits: LineEdit[] }

// Expand to complete lines once per typing burst. Two replacements in the
// same line must be sent together so the worker counts that line only once.
export function analysisInput(before: Text, after: Text, changes: ChangeDesc): AnalysisInput {
  const ranges: { from: number; to: number; newFrom: number; newTo: number }[] = []
  changes.iterChangedRanges((from, to, newFrom, newTo) => {
    const start = before.lineAt(from).from
    const end = before.lineAt(to).to
    const newEnd = after.lineAt(newTo).to
    const last = ranges.at(-1)
    if (last && start <= last.to) {
      last.to = end
      last.newTo = newEnd
    } else ranges.push({ from: start, to: end, newFrom: after.lineAt(newFrom).from, newTo: newEnd })
  })
  if (ranges.length === 1 && ranges[0].from === 0 && ranges[0].to === before.length)
    return { text: after.toString() }
  return {
    edits: ranges.map(({ from, to, newFrom, newTo }) => ({
      from,
      before: before.sliceString(from, to),
      after: after.sliceString(newFrom, newTo),
    })),
  }
}
