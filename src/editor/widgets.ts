import type { Tree } from '@lezer/common'
import { highlightCode } from '@lezer/highlight'
import { codeHighlight } from './highlight'
import { EditorView, WidgetType } from '@codemirror/view'
import { invoke } from '@tauri-apps/api/core'

export function enter(view: EditorView, anchor: number) {
  view.dispatch({ selection: { anchor }, scrollIntoView: true })
  view.focus()
}

export class TaskBox extends WidgetType {
  constructor(
    readonly offset: number,
    readonly checked: boolean,
  ) {
    super()
  }
  eq(w: TaskBox) {
    return w.checked === this.checked && w.offset === this.offset
  }
  toDOM(view: EditorView) {
    const box = document.createElement('input')
    box.type = 'checkbox'
    box.className = 'task-box'
    box.checked = this.checked
    box.setAttribute('aria-label', '切换任务状态')
    box.onchange = () => {
      const from = view.posAtDOM(box) + this.offset
      view.dispatch({
        changes: { from: from + 1, to: from + 2, insert: box.checked ? 'x' : ' ' },
        userEvent: 'input.task',
      })
      view.focus()
    }
    return box
  }
}

const dimensions = new Map<string, { width: number; height: number; displayHeight: number }>()
const pending = new WeakMap<Element, () => void>()
const loader = new IntersectionObserver((entries) => {
  for (const entry of entries) {
    if (!entry.isIntersecting) continue
    loader.unobserve(entry.target)
    pending.get(entry.target)?.()
    pending.delete(entry.target)
  }
})

export class Picture extends WidgetType {
  constructor(
    readonly path: string,
    readonly source: string,
    readonly alt: string,
    readonly embedded: boolean,
  ) {
    super()
  }
  eq(w: Picture) {
    return w.path === this.path && w.source === this.source && w.alt === this.alt
  }
  toDOM(view: EditorView) {
    const image = document.createElement('img')
    const remote = /^https?:\/\//i.test(this.source)
    image.alt = this.alt || (this.embedded ? '图片' : this.source)
    image.className = 'md-picture'
    image.decoding = 'async'
    image.onclick = () => enter(view, view.posAtDOM(image) + 2)
    const remember = () => {
      if (dimensions.size >= 256) dimensions.delete(dimensions.keys().next().value!)
      dimensions.set(this.key, {
        width: image.naturalWidth,
        height: image.naturalHeight,
        displayHeight: image.offsetHeight,
      })
      view.requestMeasure()
    }
    if (this.embedded) {
      image.loading = 'lazy'
      image.onload = remember
      image.onerror = () => {
        image.removeAttribute('width')
        image.removeAttribute('height')
        image.title = remote ? '无法加载外链图片，单击编辑路径' : '无法读取图片，单击编辑路径'
      }
      const size = dimensions.get(this.key)
      if (size) {
        image.width = size.width
        image.height = size.height
      }
      image.src = this.source
      return image
    }
    const size = dimensions.get(this.key)
    if (size) {
      image.width = size.width
      image.height = size.height
    }
    image.onload = remember
    pending.set(image, () =>
      invoke<ArrayBuffer>('read_image', { document: this.path, source: this.source }).then(
        (data) => {
          if (image.isConnected) image.src = URL.createObjectURL(new Blob([data]))
        },
        () => {
          image.title = '无法读取图片，单击编辑路径'
        },
      ),
    )
    loader.observe(image)
    return image
  }
  get key() {
    return this.path + '\n' + this.source
  }
  get estimatedHeight() {
    return dimensions.get(this.key)?.displayHeight ?? 160
  }
  destroy(image: HTMLElement) {
    if (this.embedded) return
    loader.unobserve(image)
    pending.delete(image)
    URL.revokeObjectURL((image as HTMLImageElement).src)
  }
}

function copyCode(read: () => string) {
  const copy = document.createElement('button')
  copy.className = 'copy-code'
  copy.title = '复制代码'
  copy.setAttribute('aria-label', copy.title)
  copy.onclick = async () => {
    await navigator.clipboard.writeText(read())
    copy.classList.add('copied')
    setTimeout(() => copy.classList.remove('copied'), 1200)
  }
  return copy
}

// Large fences stay in CodeMirror's virtualized document. Only materialize
// the entire body when the user actually copies it.
export class CopyFence extends WidgetType {
  constructor(readonly lines: number) {
    super()
  }
  eq(other: CopyFence) {
    return this.lines === other.lines
  }
  toDOM(view: EditorView) {
    const button = copyCode(() => {
      const { doc } = view.state
      const first = doc.lineAt(view.posAtDOM(button))
      return doc.sliceString(first.to + 1, doc.line(first.number + this.lines - 1).to)
    })
    return button
  }
}

export class CodeBlock extends WidgetType {
  constructor(
    readonly fence: string,
    readonly start: number,
    readonly end: number,
    readonly tree: Tree,
  ) {
    super()
  }
  eq(w: CodeBlock) {
    return w.fence === this.fence && w.tree === this.tree
  }
  toDOM(view: EditorView) {
    const block = document.createElement('div')
    block.className = 'code-widget'
    const code = block.appendChild(document.createElement('pre'))
    let pos = this.start
    const addLine = (start: number) => {
      const line = code.appendChild(document.createElement('div'))
      line.onclick = () => {
        const selection = window.getSelection()
        if (!selection?.isCollapsed || !selection.focusNode || !line.contains(selection.focusNode))
          return
        // A highlighted line can span several tokens. Count from the line start.
        const prefix = document.createRange()
        prefix.setStart(line, 0)
        prefix.setEnd(selection.focusNode, selection.focusOffset)
        enter(view, view.posAtDOM(block) + start + prefix.toString().length)
      }
      return line
    }
    let row = addLine(pos)
    highlightCode(
      this.fence,
      this.tree,
      codeHighlight,
      (text, classes) => {
        if (classes) {
          const token = row.appendChild(document.createElement('span'))
          token.className = classes
          token.textContent = text
        } else row.append(text)
        pos += text.length
      },
      () => {
        row = addLine(++pos)
      },
      this.start,
      this.end,
    )
    block.appendChild(copyCode(() => this.fence.slice(this.start, this.end)))
    return block
  }
}
