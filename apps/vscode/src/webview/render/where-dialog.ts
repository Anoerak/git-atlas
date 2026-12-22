import { shortName } from '../../core/format/name.ts'
import { relativeTime } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { WhereStep } from '../../core/tree/where.ts'
import { cloneFragment, cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'

function chip(name: string, off = false): HTMLElement {
  const element = cloneTemplate('t-ref-chip')
  slot(element, 'name').textContent = name
  element.classList.toggle('ui-chip--off', off)
  return element
}

function stepElement(step: WhereStep): HTMLElement {
  const element = cloneTemplate('t-where-step')
  element.classList.toggle('is-pending', step.pending)
  const title = slot(element, 'title')
  const strong = document.createElement('b')
  strong.textContent = step.strong
  title.append(strong, step.rest)
  if (step.chip) title.append(' ', chip(step.chip))
  slot(element, 'detail').textContent = step.detail
  return element
}

function stat(value: string, label: string): HTMLElement {
  const element = cloneTemplate('t-where-stat')
  slot(element, 'value').textContent = value
  slot(element, 'label').textContent = label
  return element
}

export function createWhereView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('route', 'medium')
  frame.body.append(cloneFragment('t-where-body'))
  const copy = createButton('Copy as text', 'where-copy')
  const pick = createButton('Cherry-pick onto a branch…', 'where-pick', { icon: 'cherry' })
  frame.foot.append(createNote('Read only, worked out from your local history.'), copy, pick, createButton('Close', 'dialog-close', { primary: true }))

  const sync = () => {
    const dialog = state.whereDialog
    if (!dialog) return
    const { data } = dialog
    frame.title.textContent = `Where did ${shortHash(dialog.hash)} go?`
    frame.sub.textContent = dialog.error ?? (data ? `${data.subject} · ${shortName(data.author)} · ${relativeTime(data.time, Date.now())}` : 'Looking through your local history...')
    copy.disabled = !data
    pick.disabled = !data
    const stats = [stat(String(data?.stats.branches ?? 0), 'branches contain it'), stat(String(data?.stats.tags ?? 0), 'tags contain it')]
    if (data?.stats.pullRequest) stats.push(stat(`#${data.stats.pullRequest}`, 'pull request that merged it'))
    slot(frame.body, 'stats').replaceChildren(...(data ? stats : []))
    slot(frame.body, 'steps').replaceChildren(...(data?.steps.map(stepElement) ?? []))
    slot(frame.body, 'have').replaceChildren(...(data?.have.map((name) => chip(name)) ?? []))
    slot(frame.body, 'missing').replaceChildren(...(data?.missing.map((name) => chip(name, true)) ?? []))
  }
  return { frame, sync }
}
