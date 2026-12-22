import { shortHash } from '../../core/model/commit.ts'
import type { ReflogEntry } from '../../core/model/reflog.ts'
import { absoluteTime, rowTime } from '../../core/format/time.ts'
import { entryText, KIND_LABEL } from '../../core/reflog/describe.ts'
import { cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'

const NOTE = 'Git trims the reflog after 90 days, and after 30 for commits no branch reaches.'
const EMPTY = 'There is no history yet.'
const NO_TEXT = 'No description'

function rowOf(entry: ReflogEntry, index: number, now: number): HTMLElement {
  const row = cloneTemplate('t-reflog-row')
  row.dataset.index = String(index)
  const kind = slot(row, 'kind')
  kind.textContent = KIND_LABEL[entry.kind]
  kind.dataset.kind = entry.kind
  const text = slot(row, 'text')
  text.textContent = entryText(entry.kind, entry.subject) || NO_TEXT
  text.title = entry.subject
  slot(row, 'hash').textContent = shortHash(entry.hash)
  const time = slot(row, 'time')
  time.textContent = rowTime(entry.time, now, state.dates, 'short')
  time.title = absoluteTime(entry.time)
  // The newest entry is where HEAD is now, so there is nothing to go back to.
  const current = index === 0
  slot(row, 'now').hidden = !current
  slot(row, 'restore').hidden = current || !entry.restorable
  slot(row, 'branch').hidden = current
  return row
}

function subText(branch: string | null): string {
  const base = 'Where HEAD has been, newest first.'
  return branch ? `${base} Restore puts ${branch} back to an entry, and Branch keeps one as a new branch.` : `${base} HEAD is detached, so an entry can become a branch but the branch cannot be restored.`
}

export function createReflogView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('clock', 'list')
  frame.body.append(cloneFragment('t-reflog-body'))
  frame.title.textContent = 'Undo and reflog'
  const list = slot(frame.body, 'list')
  const undo = createButton('Undo', 'reflog-undo', { primary: true, icon: 'undo' })
  frame.foot.append(createNote(NOTE), createButton('Close', 'dialog-close'), undo)

  const sync = () => {
    const dialog = state.reflogDialog
    if (!dialog) return
    const data = dialog.data
    frame.sub.textContent = data ? subText(data.branch) : ''
    const now = Date.now()
    if (data) list.replaceChildren(...(data.entries.length > 0 ? data.entries.map((entry, index) => rowOf(entry, index, now)) : [emptyText(EMPTY)]))
    else list.replaceChildren(emptyText(dialog.error ?? 'Reading the reflog...'))
    undo.querySelector('span')!.textContent = data?.undo?.title ?? 'Undo'
    undo.disabled = !data?.undo
    undo.title = data?.undo?.detail ?? data?.undoReason ?? ''
  }
  return { frame, sync }
}

function emptyText(text: string): HTMLElement {
  const element = document.createElement('div')
  element.className = 'ui-reflog__empty'
  element.textContent = text
  return element
}
