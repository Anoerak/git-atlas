import { conflictTitle, confirmLabel, fastForwardHint, incomingSummary, overlapText, stagedBlock } from '../../core/merge/text.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { MergePreviewData } from '../../core/model/merge.ts'
import { cloneFragment, cloneTemplate } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'
import { previewRow } from './preview-row.ts'

const MINUS = '−'
const MAX_FILES = 8
const NOTE = 'Nothing in your repository changes until you press Merge.'

const row = previewRow

function previewRows(preview: MergePreviewData | null, error: string | null, block: string | null): HTMLElement[] {
  if (error) return [row('warn', 'warn', error)]
  if (!preview) return [row('sync', '', 'Checking what the merge would do...')]
  if (!preview.supported) return [row('warn', 'warn', 'This version of git cannot preview a merge. You can still merge.')]
  if (preview.error) return [row('warn', 'warn', preview.error)]
  const rows: HTMLElement[] = []
  if (preview.conflicts.length > 0) {
    rows.push(row('warn', 'warn', conflictTitle(preview.conflicts.length), 'checked just now'))
    rows.push(...preview.conflicts.slice(0, MAX_FILES).map((path) => row('file', '', path, '', true)))
    if (preview.conflicts.length > MAX_FILES) rows.push(row('file', '', `and ${preview.conflicts.length - MAX_FILES} more`))
  } else if (preview.incomingCount > 0) {
    rows.push(row('check', 'ok', preview.fastForward ? 'Can be fast-forwarded, nothing to resolve' : 'No conflicts', 'checked just now'))
  }
  if (block) rows.push(row('warn', 'warn', block, preview.staged.slice(0, 2).join(' ')))
  const overlapping = preview.overlap.length > 0
  if (preview.incomingCount > 0 && preview.uncommitted > 0 && (!block || overlapping)) rows.push(row(overlapping ? 'warn' : 'check', overlapping ? 'warn' : 'ok', overlapText(preview), preview.overlap.slice(0, 3).join(' ')))
  if (preview.incomingCount > 0) rows.push(row('commit', '', `${preview.incomingCount} ${preview.incomingCount === 1 ? 'commit comes' : 'commits come'} in`, preview.incoming.map(shortHash).join(' '), false))
  return rows
}

function sub(frame: DialogFrame, preview: MergePreviewData | null): void {
  if (!preview || !preview.supported || preview.error || preview.incomingCount === 0) {
    frame.sub.textContent = preview ? (preview.error ? '' : incomingSummary(preview)) : 'Checking what the merge would do...'
    return
  }
  const added = document.createElement('span')
  added.className = 'ui-stats__add'
  added.textContent = `+${preview.additions}`
  const removed = document.createElement('span')
  removed.className = 'ui-stats__del'
  removed.textContent = `${MINUS}${preview.deletions}`
  frame.sub.replaceChildren(`${incomingSummary(preview)} · `, added, ' ', removed)
}

function radio(mode: 'ff' | 'no-ff', title: string, hint: string, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-radio')
  element.dataset.action = 'merge-mode'
  element.dataset.mode = mode
  element.setAttribute('aria-checked', String(selected))
  element.querySelector('.ui-radio__title')!.textContent = title
  element.querySelector('.ui-radio__hint')!.textContent = hint
  return element
}

export function createMergeView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('merge')
  frame.body.append(cloneFragment('t-merge-body'))
  const preview = frame.body.querySelector<HTMLElement>('[data-slot="preview"]')!
  const radios = frame.body.querySelector<HTMLElement>('[data-slot="radios"]')!
  const confirm = createButton('Merge', 'merge-confirm', { primary: true, icon: 'merge' })
  frame.foot.append(createNote(NOTE), createButton('Cancel', 'dialog-close'), confirm)

  const sync = () => {
    const dialog = state.mergeDialog
    if (!dialog) return
    frame.title.textContent = `Merge ${dialog.target} into ${dialog.into}`
    sub(frame, dialog.preview)
    const block = dialog.preview ? stagedBlock(dialog.preview, dialog.mode) : null
    preview.replaceChildren(...previewRows(dialog.preview, dialog.error, block))
    radios.replaceChildren(
      radio('ff', 'Fast-forward when possible', fastForwardHint(dialog.preview), dialog.mode === 'ff'),
      radio('no-ff', 'Always create a merge commit', 'git merge --no-ff', dialog.mode === 'no-ff'),
    )
    confirm.querySelector('span')!.textContent = confirmLabel(dialog.preview)
    confirm.disabled = (dialog.preview === null && dialog.error === null) || dialog.preview?.incomingCount === 0 || block !== null
    confirm.title = block ?? ''
  }
  return { frame, sync }
}
