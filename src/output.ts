import MarkdownIt from 'markdown-it'
import footnote from 'markdown-it-footnote'
import { invoke } from '@tauri-apps/api/core'
import { save } from '@tauri-apps/plugin-dialog'
import { LanguageDescription } from '@codemirror/language'
import { languages } from '@codemirror/language-data'
import { highlightCode } from '@lezer/highlight'
import { codeHighlight } from './editor/highlight'
import { anchorIds } from './editor/links'
import { desktop, download, imageSource, isLocal, mac, markdownFile } from './files'
import { nameOf } from './document'
import styles from './paper.css?raw'

const md = new MarkdownIt({ linkify: true }).use(footnote)

async function embedImages(article: DocumentFragment, id: string) {
  const images = new Map<string, string>()
  for (const img of article.querySelectorAll('img')) {
    const src = img.getAttribute('src') || ''
    if (/^data:image\/(?:png|jpeg|gif|webp);base64,/i.test(src)) continue
    const ext = /\.(png|jpe?g|gif|webp)$/i.exec(src)?.[1].toLowerCase()
    if (!ext || !isLocal(id) || /^(?:[a-z]+:|[/\\])/i.test(src)) {
      img.replaceWith('[' + (img.alt || '图片') + ']')
      continue
    }
    let data = images.get(src)
    if (!data) {
      const bytes = await invoke<ArrayBuffer>('read_image', {
        document: id,
        source: decodeURIComponent(src),
      })
      const type = 'image/' + (ext === 'jpg' ? 'jpeg' : ext)
      data = await imageSource('', new File([bytes], nameOf(src), { type }))
      images.set(src, data)
    }
    img.src = data
  }
}

async function highlight(block: HTMLElement) {
  const name = block.className.match(/language-(\S+)/)?.[1]
  const lang = name && LanguageDescription.matchLanguageName(languages, name)
  if (!lang) return
  const text = block.textContent!
  const tree = (await lang.load()).language.parser.parse(text)
  block.replaceChildren()
  highlightCode(
    text,
    tree,
    codeHighlight,
    (s, cls) => {
      if (!cls) return block.append(s)
      const span = document.createElement('span')
      span.className = cls
      span.textContent = s
      block.append(span)
    },
    () => block.append('\n'),
  )
}

function contents(article: HTMLElement) {
  const heads = Array.from(article.querySelectorAll('h1,h2,h3,h4,h5,h6'))
  const titles = heads.map((h) => ({ title: h.textContent!, level: Number(h.tagName[1]), from: 0 }))
  const ids = anchorIds(titles)
  heads.forEach((h, i) => (h.id = ids[i]))
  for (const p of article.querySelectorAll('p')) {
    if (p.children.length || !/^\[toc\]$/i.test(p.textContent!.trim())) continue
    const nav = document.createElement('nav')
    titles.forEach(({ title, level }, i) => {
      const link = document.createElement('a')
      link.href = '#' + ids[i]
      link.style.marginLeft = level - 1 + 'em'
      link.textContent = title
      nav.append(link)
    })
    p.replaceWith(nav)
  }
}

async function render(id: string, text: string) {
  // Keep images inert until local assets have been resolved through the desktop scope.
  const template = document.createElement('template')
  template.innerHTML = md.render(text)
  const article = document.createElement('article')
  article.className = 'hm-paper'
  await embedImages(template.content, id)
  article.append(template.content)
  contents(article)
  for (const li of article.querySelectorAll('li')) {
    const node = li.querySelector(':scope > p')?.firstChild ?? li.firstChild
    if (node?.nodeType === Node.TEXT_NODE)
      node.textContent = node.textContent!.replace(/^\[([ xX])\] /, (_, x) => (x === ' ' ? '☐ ' : '☑ '))
  }
  for (const block of article.querySelectorAll<HTMLElement>('pre > code')) await highlight(block)
  return article
}

function preview(article: HTMLElement, pdf: boolean) {
  const panel = document.createElement('div')
  panel.id = 'print-preview'
  panel.role = 'dialog'
  panel.setAttribute('aria-label', pdf ? '导出 PDF' : '打印预览')
  panel.innerHTML =
    '<div class="print-bar"><button>返回</button><span></span><button>打印…</button></div>'
  const style = document.createElement('style')
  style.textContent = styles
  const [back, print] = panel.querySelectorAll('button')
  const hint = panel.querySelector('span')!
  if (pdf) {
    print.textContent = '打开打印窗口…'
    hint.textContent = mac
      ? '在打印窗口选择「PDF」→「存储为 PDF」'
      : '在打印窗口选择「另存为 PDF」或 PDF 打印机'
  } else hint.textContent = '打印预览'
  const root = document.getElementById('root')!
  const previous = document.activeElement as HTMLElement
  root.inert = true
  panel.append(style, article)
  document.body.append(panel)
  back.onclick = () => {
    window.removeEventListener('keydown', key)
    panel.remove()
    root.inert = false
    previous.focus()
  }
  function key(e: KeyboardEvent) {
    if (e.key === 'Escape') back.click()
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'p') {
      e.preventDefault()
      print.click()
    }
  }
  window.addEventListener('keydown', key)
  print.onclick = async () => {
    await document.fonts.ready
    await Promise.all(Array.from(article.querySelectorAll('img'), (img) => img.decode().catch(() => {})))
    if (desktop) await invoke('print_document').catch((e) => (hint.textContent = String(e)))
    else window.print()
  }
  print.focus()
}

export async function exportDocument(id: string, text: string, mode: 'pdf' | 'print' | 'html') {
  const title = nameOf(id).replace(markdownFile, '')
  if (mode !== 'html') return preview(await render(id, text), mode === 'pdf')
  const defaultPath = title + '.html'
  const path = desktop
    ? await save({ defaultPath, filters: [{ name: 'HTML', extensions: ['html'] }] })
    : defaultPath
  if (!path) return
  const article = await render(id, text)
  const html =
    '<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>' +
    md.utils.escapeHtml(title) +
    '</title><style>' +
    styles +
    '</style></head><body>' +
    article.outerHTML +
    '</body></html>'
  if (desktop) await invoke('export_html', { path, text: html })
  else download(path, html, 'text/html')
}
