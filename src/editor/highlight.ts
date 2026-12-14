import { tagHighlighter, tags as t } from '@lezer/highlight'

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
