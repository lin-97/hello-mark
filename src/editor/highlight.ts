import { Language, LanguageDescription, ParseContext } from '@codemirror/language'
import { languages } from '@codemirror/language-data'
import type { Text } from '@codemirror/state'
import { Parser, type Tree } from '@lezer/common'
import { tagHighlighter, tags as t } from '@lezer/highlight'

// A single very large token stream can occupy CodeMirror's entire idle
// budget while scrolling. Let the same parser advance a few ms per frame.
type HighlightJob = { ready: Promise<void>; tree?: Tree }
const jobs = new WeakMap<Text, Map<number, HighlightJob>>()

export function cancelHighlight(doc: Text) {
  jobs.delete(doc)
}

function parsed(tree: Tree, to: number) {
  return { parsedPos: to, stoppedAt: null, stopAt() {}, advance: () => tree }
}

function highlightInFrames(doc: Text, parser: Parser, args: Parameters<Parser['createParse']>) {
  const [input, , ranges] = args
  const { from, to } = ranges[0]
  const blocks = jobs.get(doc) ?? new Map<number, HighlightJob>()
  let job = blocks.get(from)
  if (!job) {
    jobs.set(doc, blocks)
    const work = parser.startParse(...args)
    const ready = new Promise<void>((resolve) => {
      function run() {
        if (jobs.get(doc) !== blocks) return resolve()
        const deadline = performance.now() + 5
        do {
          const tree = work.advance()
          if (tree) {
            job!.tree = tree
            return resolve()
          }
        } while (performance.now() < deadline)
        requestAnimationFrame(run)
      }
      // Continuous typing invalidates the document before this work is useful.
      setTimeout(run, 100)
    })
    job = { ready }
    blocks.set(from, job)
  }
  if (job.tree) return parsed(job.tree, to)
  // Highlight the opening lines immediately. Notify the language scheduler
  // to revisit the remaining range once the complete tree is available.
  const end = from + 6000
  ParseContext.getSkippingParser(job.ready)
    .startParse(input, [], [{ from: end, to }])
    .advance()
  return parser.startParse(input, [], [{ from, to: end }])
}

// Markdown may stop midway through a long fence. When only the paragraph
// before it changed, Lezer already has the complete requested prefix.
class FenceParser extends Parser {
  constructor(readonly language: Parser) {
    super()
  }
  createParse(...args: Parameters<Parser['createParse']>) {
    const [, fragments, ranges] = args
    const { from, to } = ranges[0]
    const previous = fragments[0]
    const unchanged =
      ranges.length === 1 &&
      previous &&
      previous.from === from &&
      previous.offset === -from &&
      previous.to === from + previous.tree.length
    if (unchanged && previous.to === to) return parsed(previous.tree, to)
    const context = ParseContext.get()
    if (ranges.length === 1 && to - from > 200000 && context)
      return highlightInFrames(context.state.doc, this.language, args)
    const parse = this.language.startParse(...args)
    if (!unchanged || previous.to > to) return parse
    return {
      get parsedPos() {
        return parse.parsedPos
      },
      get stoppedAt() {
        return parse.stoppedAt
      },
      stopAt(pos: number) {
        parse.stopAt(pos)
      },
      advance() {
        return (parse.stoppedAt ?? to) <= previous.to ? previous.tree : parse.advance()
      },
    }
  }
}

// Use Markdown's existing mixed-language pass and lazy loader. A separate
// parseCode extension would also walk non-code nodes in every document.
const fenced = new WeakMap<Language, Language>()
export function fencedLanguage(info: string) {
  const description = LanguageDescription.matchLanguageName(languages, info, true)
  if (!description?.support) return description ?? null
  const lang = description.support.language
  let result = fenced.get(lang)
  if (!result) {
    result = new Language(lang.data, new FenceParser(lang.parser), [], lang.name)
    fenced.set(lang, result)
  }
  return result
}

// The live block and the editable lines consume the same Lezer tokens.
export const codeHighlight = tagHighlighter([
  { tag: [t.keyword, t.modifier, t.operatorKeyword], class: 'syntax-keyword' },
  {
    tag: [
      t.function(t.variableName),
      t.function(t.propertyName),
      t.definition(t.variableName),
      t.macroName,
    ],
    class: 'syntax-function',
  },
  { tag: [t.typeName, t.className, t.namespace, t.tagName], class: 'syntax-type' },
  { tag: [t.string, t.regexp, t.character], class: 'syntax-string' },
  { tag: [t.number, t.bool, t.null, t.atom, t.constant(t.variableName)], class: 'syntax-value' },
  { tag: [t.propertyName, t.attributeName], class: 'syntax-property' },
  { tag: t.comment, class: 'syntax-comment' },
])
