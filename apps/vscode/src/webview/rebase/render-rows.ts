import { shortName } from '../../core/format/name.ts'
import { absoluteTime, rowTime } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { RebaseCommit } from '../../core/model/rebase.ts'
import { actionInfo } from '../../core/rebase/actions.ts'
import { buildRows } from '../../core/rebase/rows.ts'
import type { RowModel } from '../../core/rebase/rows.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { createBadge } from '../render/badge.ts'
import { fillLane } from './lane.ts'
import { rb } from './store.ts'

const MINUS = '−'
const PLACEHOLDER_ACTION = 'Onto'

function stats(commit: RebaseCommit): string {
  if (commit.files === 0) return 'No file changes'
  const files = `${commit.files} ${commit.files === 1 ? 'file' : 'files'}`
  return `${files} +${commit.additions} ${MINUS}${commit.deletions}`
}

function fillAction(row: HTMLElement, model: RowModel | null): void {
  const button = slot<HTMLButtonElement>(row, 'action')
  for (const name of [...button.classList].filter((item) => item.startsWith('ui-rb-action--'))) button.classList.remove(name)
  if (!model || model.kind === 'locked') {
    button.disabled = true
    button.classList.add('ui-rb-action--off')
    slot(row, 'action-label').textContent = model ? 'Skipped' : PLACEHOLDER_ACTION
    setIcon(slot(row, 'action-icon'), model ? 'lock' : 'branch')
    button.querySelector('.ui-rb-action__chevron')?.setAttribute('hidden', '')
    return
  }
  const info = actionInfo(model.action!)
  button.classList.add(`ui-rb-action--${info.action}`)
  slot(row, 'action-label').textContent = info.label
  setIcon(slot(row, 'action-icon'), info.icon)
}

function fillCommit(row: HTMLElement, commit: RebaseCommit, model: RowModel | null, upstream: string | null): void {
  slot(row, 'subject').textContent = model?.subject ?? commit.subject
  slot(row, 'edited').hidden = !model?.edited
  const meta = slot(row, 'meta')
  meta.textContent = model?.note ?? stats(commit)
  meta.classList.toggle('is-warn', model?.warn === true)
  slot(row, 'badges').replaceChildren(...commit.badges.map((badge) => createBadge(badge, 0)))
  const cloud = slot(row, 'cloud')
  cloud.hidden = !commit.pushed
  cloud.title = commit.pushed && upstream ? `Already on ${upstream}: changing it needs a force push` : ''
  slot(row, 'author').textContent = shortName(commit.authorName)
  // The columns drop out of a narrow table, so the full values stay in the tooltips.
  slot(row, 'author').parentElement!.title = commit.authorName
  fillAvatar(slot(row, 'avatar'), commit.authorName, commit.avatar)
  const date = slot(row, 'date')
  date.textContent = rowTime(commit.authorTime, rb.now, 'relative', 'short')
  date.title = absoluteTime(commit.authorTime)
  const hash = slot(row, 'hash')
  hash.textContent = shortHash(commit.hash)
  hash.title = commit.hash
  row.dataset.hash = commit.hash
}

function fillStatus(row: HTMLElement, model: RowModel | null): void {
  const mark = slot(row, 'status')
  mark.classList.toggle('is-ok', model?.status === 'ok')
  mark.classList.toggle('is-warn', model?.status === 'warn')
  mark.hidden = !model || model.status === 'none'
  if (model?.status === 'warn') setIcon(mark.querySelector('.ui-icon')!, 'warn')
  else setIcon(mark.querySelector('.ui-icon')!, 'check')
}

// One row per commit, newest first, then the base the commits are replayed on.
export function createRows(): HTMLElement[] {
  const { source, plan, index, check, selected } = rb
  if (!source || !plan) return []
  const models = buildRows(plan, index, check, source.label)
  const rows = models.map((model, at) => {
    const commit = index.get(model.hash)!
    const row = cloneTemplate('t-rb-row')
    fillCommit(row, commit, model, source.upstream)
    fillAction(row, model)
    fillStatus(row, model)
    fillLane(row.querySelector('.ui-rb-row__lane')!, { first: at === 0, last: false, joinUp: model.joinUp, joinDown: model.joinDown, node: model.kind === 'locked' ? 'ring' : model.action === 'drop' ? 'dropped' : 'fill' })
    row.classList.toggle('is-selected', model.hash === selected)
    row.classList.toggle('is-dropped', model.action === 'drop')
    row.classList.toggle('is-locked', model.kind === 'locked')
    row.setAttribute('aria-selected', String(model.hash === selected))
    return row
  })
  const base = cloneTemplate('t-rb-row')
  fillCommit(base, source.base, null, null)
  slot(base, 'meta').textContent = 'The commits above are replayed on top of this one'
  slot(base, 'cloud').hidden = true
  fillAction(base, null)
  fillStatus(base, null)
  fillLane(base.querySelector('.ui-rb-row__lane')!, { first: false, last: true, joinUp: false, joinDown: false, node: 'ring', base: true })
  base.classList.add('is-base')
  base.removeAttribute('role')
  delete base.dataset.hash
  return [...rows, base]
}
