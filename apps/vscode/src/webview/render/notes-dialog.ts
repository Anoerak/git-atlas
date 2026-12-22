import { buildReleaseNotes } from '../../core/notes/markdown.ts'
import { describeNotes } from '../../core/notes/describe.ts'
import { codeSpans, parseNotes } from '../../core/notes/preview.ts'
import type { NotesResult } from '../../core/model/notes.ts'
import { cloneFragment, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'

const NOTE = 'Titles come from the pull request merge commits, so a branch name is used when the merge has no title.'

function span(className: string, text: string): HTMLElement {
  const element = document.createElement('span')
  element.className = className
  element.textContent = text
  return element
}

// One row per line, with the same few colours as a Markdown editor.
function sourceLine(line: string): HTMLElement {
  const row = document.createElement('div')
  row.className = 'ui-notes__line'
  if (line.startsWith('#')) {
    row.append(span('md-h', line))
    return row
  }
  const bullet = line.startsWith('- ')
  if (bullet) row.append(span('md-d', '- '))
  const text = bullet ? line.slice(2) : line
  row.append(...codeSpans(text).map((part) => (part.code ? span('md-c', `\`${part.text}\``) : part.text)))
  if (line === '') row.append(' ')
  return row
}

function previewNodes(markdown: string): HTMLElement[] {
  const nodes: HTMLElement[] = []
  let list: HTMLUListElement | null = null
  for (const block of parseNotes(markdown)) {
    if (block.kind !== 'item') {
      list = null
      const heading = document.createElement(block.kind === 'title' ? 'h2' : 'h3')
      heading.textContent = block.text
      nodes.push(heading)
      continue
    }
    if (!list) {
      list = document.createElement('ul')
      nodes.push(list)
    }
    const item = document.createElement('li')
    item.append(...codeSpans(block.text).map((part) => (part.code ? Object.assign(document.createElement('code'), { textContent: part.text }) : part.text)))
    for (const text of block.body) {
      const body = document.createElement('div')
      body.className = 'ui-notes__body'
      body.textContent = text
      item.append(body)
    }
    list.append(item)
  }
  return nodes
}

export function createNotesView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('file', 'wide')
  frame.body.append(cloneFragment('t-notes-body'))
  frame.title.textContent = 'Release notes'
  const open = createButton('Open in editor', 'notes-open', { icon: 'open' })
  const copy = createButton('Copy Markdown', 'notes-copy', { primary: true, icon: 'copy' })
  frame.foot.append(createNote(NOTE), open, copy)
  const body = frame.body
  const source = slot(body, 'source')
  const preview = slot(body, 'preview')

  const sync = () => {
    const dialog = state.notesDialog
    if (!dialog) return
    const { options, data, tab } = dialog
    frame.sub.textContent = `From ${dialog.from} to ${dialog.to}. Copy the result into your changelog or a GitHub release.`
    slot(body, 'from').textContent = dialog.from
    slot(body, 'to').textContent = dialog.to
    for (const item of body.querySelectorAll<HTMLElement>('[data-action="notes-group"]')) item.classList.toggle('is-active', item.dataset.group === options.group)
    for (const item of body.querySelectorAll<HTMLElement>('[data-action="notes-tab"]')) item.classList.toggle('is-active', item.dataset.tab === tab)
    for (const box of body.querySelectorAll<HTMLInputElement>('[data-action="notes-option"]')) box.checked = options[box.dataset.option as 'hash' | 'author' | 'body']
    // Grouped by author, the name is already the heading of each list.
    slot<HTMLInputElement>(body, 'option-author').disabled = options.group === 'author'
    const result: NotesResult | null = data ? buildReleaseNotes(data, options) : null
    const summary = slot(body, 'summary')
    summary.replaceChildren(...(result ? describeNotes(result.summary, options.group, data?.truncated === true).flatMap((text) => [text, document.createElement('br')]).slice(0, -1) : [dialog.error ?? 'Reading the commits...']))
    slot(body, 'lines').textContent = result ? `${result.lines} lines` : ''
    source.hidden = tab !== 'markdown'
    preview.hidden = tab !== 'preview'
    source.replaceChildren(...(result ? result.markdown.replace(/\n$/, '').split('\n').map(sourceLine) : []))
    preview.replaceChildren(...(result ? previewNodes(result.markdown) : []))
    open.disabled = copy.disabled = result === null
  }
  return { frame, sync }
}
