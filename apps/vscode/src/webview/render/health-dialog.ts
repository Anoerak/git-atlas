import { FILTERS, countFilters, isDeletable, tickedBranches, visibleBranches } from '../../core/health/filter.ts'
import type { HealthFilter } from '../../core/health/filter.ts'
import { absoluteTime, rowTime } from '../../core/format/time.ts'
import type { HealthBranch, HealthData } from '../../core/model/health.ts'
import { cloneFragment, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import type { HealthDialogState } from '../state/app-state.ts'
import { createButton, createFrame, createNote } from './dialog-frame.ts'
import type { DialogFrame } from './dialog-frame.ts'

const NOTE = 'Branches that are checked out, main or release branches cannot be ticked. Git Atlas asks once before it deletes.'
const NOTE_REMOTE = 'Deleting a remote branch removes it on the remote for everyone. Git Atlas asks once before it does.'

const FLAGS: { test: (branch: HealthBranch) => boolean; flag: string; label: string; tip: (branch: HealthBranch, base: string) => string }[] = [
  { test: (b) => b.merged, flag: 'merged', label: 'Merged', tip: (_b, base) => `Every commit is already in ${base}` },
  { test: (b) => b.gone, flag: 'gone', label: 'Gone', tip: () => 'The remote branch it tracked was deleted, usually after a pull request was merged' },
  { test: (b) => b.stale, flag: 'stale', label: 'Stale', tip: (b) => `No commit since ${absoluteTime(b.time)}` },
  { test: (b) => b.localOnly, flag: 'local', label: 'Local only', tip: () => 'Has commits that exist on no remote and in no other branch' },
]

function flagOf(label: string, flag: string, title: string): HTMLElement {
  const chip = document.createElement('b')
  chip.className = 'ui-health__flag'
  chip.dataset.flag = flag
  chip.textContent = label
  chip.title = title
  return chip
}

function countText(branch: HealthBranch): string {
  return branch.ahead === null || branch.behind === null ? '' : `↑${branch.ahead} ↓${branch.behind}`
}

function rowOf(branch: HealthBranch, base: string, now: number): HTMLElement {
  const row = cloneTemplate('t-health-row')
  row.dataset.name = branch.fullName
  const box = row.querySelector<HTMLInputElement>('input')!
  box.disabled = !isDeletable(branch)
  box.setAttribute('aria-label', `Select ${branch.name}`)
  setIcon(slot(row, 'icon'), branch.kind === 'remote' ? 'cloud' : 'branch')
  const name = slot(row, 'name')
  name.textContent = branch.name
  name.title = branch.name
  const flags = slot(row, 'flags')
  if (branch.protectedReason) {
    const reason = cloneTemplate('t-health-lock')
    slot(reason, 'reason').textContent = branch.protectedReason
    flags.append(reason)
  } else flags.append(...FLAGS.filter((entry) => entry.test(branch)).map((entry) => flagOf(entry.label, entry.flag, entry.tip(branch, base))))
  const count = slot(row, 'count')
  count.textContent = countText(branch)
  count.title = branch.ahead === null ? '' : `${branch.ahead} commits that ${base} does not have, and ${branch.behind} that it has and this branch does not`
  const time = slot(row, 'time')
  time.textContent = rowTime(branch.time, now, state.dates, 'long')
  time.title = absoluteTime(branch.time)
  slot(row, 'author').textContent = branch.author
  return row
}

function filterButton(filter: (typeof FILTERS)[number]): HTMLButtonElement {
  const button = document.createElement('button')
  button.className = 'ui-segmented__item'
  button.dataset.action = 'health-filter'
  button.dataset.filter = filter.id
  button.title = filter.tip
  button.innerHTML = `${filter.label}<i class="ui-health__n"></i>`
  return button
}

function subText(data: HealthData | null): string {
  if (!data) return ''
  return data.base ? 'Find finished and abandoned branches, oldest first, and delete them together.' : 'No main branch was found, so nothing can be called merged. Choose a branch to compare with.'
}

export function createHealthView(): { frame: DialogFrame; sync: () => void } {
  const frame = createFrame('pulse', 'list')
  frame.body.append(cloneFragment('t-health-body'))
  frame.title.textContent = 'Branch health'
  const body = frame.body
  const query = slot<HTMLInputElement>(body, 'query')
  const master = slot<HTMLInputElement>(body, 'all')
  const list = slot(body, 'list')
  const filters = slot(body, 'filters')
  filters.append(...FILTERS.map(filterButton))
  const note = createNote(NOTE)
  const remove = createButton('Delete', 'health-delete', { primary: true, danger: true, icon: 'trash' })
  frame.foot.append(note, createButton('Close', 'dialog-close'), remove)
  let drawn: { data: HealthData | null; kind: string; filter: HealthFilter; query: string; error: string | null } | null = null

  const rebuild = (dialog: HealthDialogState, rows: HealthBranch[]) => {
    const data = dialog.data
    if (!data) list.replaceChildren(emptyText(dialog.error ?? 'Reading the branches...'))
    else {
      const now = Date.now()
      const base = data.base ?? 'the main branch'
      list.replaceChildren(...(rows.length > 0 ? rows.map((branch) => rowOf(branch, base, now)) : [emptyText('No branches match.')]))
    }
    drawn = { data, kind: dialog.kind, filter: dialog.filter, query: dialog.query, error: dialog.error }
  }

  const sync = () => {
    const dialog = state.healthDialog
    if (!dialog) return
    const data = dialog.data
    const view = { kind: dialog.kind, filter: dialog.filter, query: dialog.query }
    const rows = data ? visibleBranches(data.branches, view) : []
    frame.sub.textContent = subText(data)
    if (!drawn || drawn.data !== data || drawn.kind !== dialog.kind || drawn.filter !== dialog.filter || drawn.query !== dialog.query || drawn.error !== dialog.error) rebuild(dialog, rows)

    const ticked = new Set(dialog.selected)
    for (const row of list.querySelectorAll<HTMLElement>('.ui-health__row')) {
      const on = ticked.has(row.dataset.name ?? '')
      row.querySelector('input')!.checked = on
      row.classList.toggle('is-ticked', on)
    }
    const deletable = rows.filter(isDeletable)
    const tickedRows = data ? tickedBranches(data.branches, view, dialog.selected) : []
    master.disabled = deletable.length === 0
    master.checked = deletable.length > 0 && tickedRows.length === deletable.length
    master.indeterminate = tickedRows.length > 0 && tickedRows.length < deletable.length

    const ofKind = data ? data.branches.filter((branch) => branch.kind === dialog.kind) : []
    const counts = countFilters(ofKind)
    for (const button of filters.querySelectorAll<HTMLElement>('[data-filter]')) {
      button.classList.toggle('is-active', button.dataset.filter === dialog.filter)
      button.querySelector('i')!.textContent = data ? String(counts[button.dataset.filter as HealthFilter]) : ''
    }
    for (const button of body.querySelectorAll<HTMLElement>('[data-kind]')) {
      const kind = button.dataset.kind as HealthBranch['kind']
      button.classList.toggle('is-active', kind === dialog.kind)
      button.querySelector('i')!.textContent = data ? String(data.branches.filter((branch) => branch.kind === kind).length) : ''
    }
    if (query.value !== dialog.query) query.value = dialog.query
    slot(body, 'base').textContent = data?.base ?? 'none'

    const unmerged = tickedRows.filter((branch) => !branch.merged).length
    remove.querySelector('span')!.textContent = tickedRows.length > 0 ? `Delete ${tickedRows.length}` : 'Delete'
    remove.disabled = tickedRows.length === 0 || state.busy
    remove.title = tickedRows.length === 0 ? 'Tick the branches to delete' : unmerged > 0 ? `${unmerged} of them have commits that ${data?.base ?? 'the main branch'} does not have` : 'Delete the ticked branches'
    const notice = state.notice
    note.textContent = notice ? notice.text : dialog.kind === 'remote' ? NOTE_REMOTE : NOTE
    note.classList.toggle('is-error', notice?.kind === 'error')
  }
  return { frame, sync }
}

function emptyText(text: string): HTMLElement {
  const element = document.createElement('div')
  element.className = 'ui-health__empty'
  element.textContent = text
  return element
}
