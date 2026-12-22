import { shortHash } from '../../core/model/commit.ts'
import type { PickPlan } from '../../core/model/pick.ts'
import { CURRENT_NOTE, SAFE_NOTE, advanceText, checkoutHint, conflictExplain, conflictHeading, confirmLabel, NO_MERGE_TREE, pickMessage, pickTitle, stayHint } from '../../core/tree/pick-text.ts'
import { cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'
import { previewRow } from './preview-row.ts'

const MINUS = '−'
const MAX_FILES = 8

const counts = (additions: number | null, deletions: number | null): string => `+${additions ?? 0} ${MINUS}${deletions ?? 0}`

function previewRows(plan: PickPlan | null, error: string | null): HTMLElement[] {
  if (error) return [previewRow('warn', 'warn', error)]
  if (!plan) return [previewRow('sync', '', 'Checking what the cherry-pick would do...')]
  if (plan.alreadyHas) return [previewRow('warn', 'warn', `${plan.target} already has this commit.`)]
  if (plan.empty && !plan.current) return [previewRow('warn', 'warn', `${plan.target} already has this change, so there is nothing to add.`)]
  if (plan.current) return [previewRow('commit', '', CURRENT_NOTE)]
  if (!plan.supported) return [previewRow('warn', 'warn', NO_MERGE_TREE)]
  if (plan.error) return [previewRow('warn', 'warn', plan.error)]
  const rows: HTMLElement[] = []
  const bad = plan.files.filter((file) => file.conflict !== null)
  rows.push(bad.length > 0 ? previewRow('warn', 'warn', conflictHeading(bad.length), 'checked just now') : previewRow('check', 'ok', 'Applies cleanly', 'checked just now'))
  for (const file of plan.files.slice(0, MAX_FILES)) {
    rows.push(file.conflict ? previewRow('file', 'warn', file.path, file.conflict, true) : previewRow(bad.length > 0 ? 'check' : 'file', bad.length > 0 ? 'ok' : '', file.path, counts(file.additions, file.deletions), true))
  }
  if (plan.files.length > MAX_FILES) rows.push(previewRow('file', '', `and ${plan.files.length - MAX_FILES} more`))
  if (plan.note) rows.push(previewRow('commit', '', plan.note))
  if (bad.length === 0) rows.push(previewRow('commit', '', advanceText(plan, state.refs?.branches.find((branch) => branch.name === plan.target)?.upstream ?? null)))
  return rows
}

function radio(mode: 'stay' | 'checkout', title: string, hint: string, selected: boolean): HTMLElement {
  const element = cloneTemplate('t-radio')
  element.dataset.action = 'pick-where'
  element.dataset.mode = mode
  element.setAttribute('aria-checked', String(selected))
  element.querySelector('.ui-radio__title')!.textContent = title
  element.querySelector('.ui-radio__hint')!.textContent = hint
  return element
}

function messagePreview(plan: PickPlan, record: boolean): HTMLElement {
  const [first = '', ...rest] = pickMessage(plan.message, plan.hash, record).split('\n')
  const box = document.createElement('div')
  const strong = document.createElement('b')
  strong.textContent = first
  box.append(strong, document.createElement('br'), rest.join('\n'))
  return box
}

export function createPickView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('cherry', 'medium')
  frame.body.append(cloneFragment('t-pick-body'))
  const note = createNote('')
  const checkout = createButton('', 'pick-checkout-target')
  const confirm = createButton('Cherry-pick', 'pick-confirm', { primary: true, icon: 'cherry' })
  frame.foot.append(note, createButton('Cancel', 'dialog-close'), checkout, confirm)

  const sync = () => {
    const dialog = state.pickDialog
    if (!dialog) return
    const { plan } = dialog
    const conflict = (plan?.conflicts.length ?? 0) > 0
    const usable = plan !== null && !plan.alreadyHas && !(plan.empty && !plan.current) && (plan.current || (plan.supported && !plan.error && !conflict))
    frame.title.textContent = plan ? pickTitle(plan) : `Cherry-pick ${shortHash(dialog.hash)} onto ${dialog.target}`
    const additions = plan?.files.reduce((sum, file) => sum + (file.additions ?? 0), 0) ?? 0
    const deletions = plan?.files.reduce((sum, file) => sum + (file.deletions ?? 0), 0) ?? 0
    frame.sub.textContent = plan ? `${plan.files.length} ${plan.files.length === 1 ? 'file changes' : 'files change'} · ${counts(additions, deletions)}` : ''
    slot(frame.body, 'commit').textContent = plan ? `${shortHash(plan.hash)} ${plan.subject}` : shortHash(dialog.hash)
    slot(frame.body, 'branch').textContent = dialog.target
    slot(frame.body, 'preview').replaceChildren(...previewRows(plan, dialog.error))
    const explain = slot(frame.body, 'explain')
    explain.hidden = !(conflict && plan !== null && !plan.current)
    explain.textContent = explain.hidden ? '' : conflictExplain(dialog.target)
    const head = state.refs?.head.name ?? 'the current branch'
    const choose = usable && !plan.current
    slot(frame.body, 'radios').replaceChildren(
      ...(choose
        ? [
            radio('stay', `Add it to ${dialog.target} and stay on ${head}`, stayHint(plan.uncommitted), !dialog.checkout),
            radio('checkout', `Check out ${dialog.target} afterwards`, checkoutHint(plan.uncommitted), dialog.checkout),
          ]
        : []),
    )
    slot(frame.body, 'record-row').hidden = !usable
    frame.body.querySelector<HTMLInputElement>('[data-option="record"]')!.checked = dialog.record
    const message = slot(frame.body, 'message')
    message.hidden = !usable
    message.replaceChildren(...(usable ? [messagePreview(plan, dialog.record)] : []))
    note.textContent = plan?.current ? CURRENT_NOTE : SAFE_NOTE
    checkout.hidden = !(conflict && plan !== null && !plan.current)
    checkout.querySelector('span')!.textContent = `Check out ${dialog.target}…`
    confirm.querySelector('span')!.textContent = plan ? confirmLabel(plan) : 'Cherry-pick'
    confirm.disabled = !usable
  }
  return { frame, sync }
}
