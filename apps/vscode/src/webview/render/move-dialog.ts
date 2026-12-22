import { shortHash } from '../../core/model/commit.ts'
import { PLAN_LIST_LENGTH } from '../../core/model/move.ts'
import { checkoutRow, confirmLabel, headline, isBlocked, isForward, listHeading, moveTitle, oldPositionNote, upstreamRow } from '../../core/tree/move-text.ts'
import { cloneFragment, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'
import { previewRow } from './preview-row.ts'

export function createMoveView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('move', 'medium')
  frame.body.append(cloneFragment('t-move-body'))
  const note = createNote('')
  const confirm = createButton('Move branch', 'move-confirm', { primary: true, icon: 'move' })
  frame.foot.append(note, createButton('Cancel', 'dialog-close'), confirm)

  const sync = () => {
    const dialog = state.moveDialog
    if (!dialog) return
    const { plan } = dialog
    frame.title.textContent = plan ? moveTitle(plan) : `Move ${dialog.branch} to ${shortHash(dialog.hash)}`
    frame.sub.textContent = dialog.error ?? plan?.subject ?? ''
    slot(frame.body, 'branch').textContent = dialog.branch
    slot(frame.body, 'hashes').textContent = plan ? `${shortHash(plan.from)} → ${shortHash(plan.to)}` : ''
    const rows: HTMLElement[] = []
    if (dialog.error) rows.push(previewRow('warn', 'warn', dialog.error))
    else if (!plan) rows.push(previewRow('sync', '', 'Checking what the move would do...'))
    else {
      const head = headline(plan)
      rows.push(previewRow(head.tone === 'ok' ? 'check' : 'warn', head.tone, head.text, head.note))
      rows.push(previewRow(isBlocked(plan) ? 'warn' : 'check', isBlocked(plan) ? 'warn' : 'ok', checkoutRow(plan)))
      const upstream = upstreamRow(plan)
      if (upstream) rows.push(previewRow('commit', '', upstream))
    }
    slot(frame.body, 'preview').replaceChildren(...rows)
    const shown = plan ? (isForward(plan) ? plan.adds : plan.leaves) : []
    const total = plan ? (isForward(plan) ? plan.addCount : plan.leaveCount) : 0
    const list = shown.map((commit) => previewRow('commit', '', commit.subject, shortHash(commit.hash)))
    if (total > PLAN_LIST_LENGTH) list.push(previewRow('commit', '', `and ${total - PLAN_LIST_LENGTH} more`))
    slot(frame.body, 'list-block').hidden = list.length === 0
    slot(frame.body, 'list-label').textContent = plan ? listHeading(plan) : ''
    slot(frame.body, 'list').replaceChildren(...list)
    note.textContent = plan ? oldPositionNote(plan) : ''
    confirm.querySelector('span')!.textContent = plan ? confirmLabel(plan) : 'Move branch'
    confirm.classList.toggle('ui-button--danger', plan !== null && !isForward(plan))
    confirm.disabled = !plan || isBlocked(plan)
  }
  return { frame, sync }
}
