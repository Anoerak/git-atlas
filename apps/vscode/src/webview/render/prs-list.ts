import { applyScope, filterText } from '../../core/pr/view/pr-scope.ts'
import { sortSections } from '../../core/pr/view/pr-sort.ts'
import type { PrRow, PrSection } from '../../core/pr/view/pr-page.ts'
import { inboxRowMenu } from '../../core/pr/view/inbox-menu.ts'
import { prRowMenu } from '../../core/pr/view/pr-menu.ts'
import type { InboxItem } from '../../core/pr/view/inbox-page.ts'
import { runMenuCommand } from '../app/menu-commands.ts'
import { openPr, openThread, selectPr, selectThread } from '../app/pr-flow.ts'
import { byId, cloneTemplate } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { showMenu } from './context-menu.ts'
import { createInboxCompactRow, createInboxTableRow } from './inbox-rows.ts'
import { createCompactRow, createGroup, createTableRow } from './pr-rows.ts'
import { emptyState } from './prs-empty.ts'

// The ids on screen in order, for the arrow keys.
let ids: string[] = []

export const visiblePrs = (): PrSection[] => sortSections(filterText(applyScope(state.pr.pr.sections, state.prScope), state.prText), state.prSort)

function header(template: string): HTMLElement {
  const head = cloneTemplate(template)
  if (template === 't-pr-th') {
    const sorted = head.querySelector<HTMLElement>(`[data-key="${state.prSort.key}"]`)
    sorted?.classList.add('is-sorted')
    sorted?.setAttribute('aria-sort', state.prSort.dir === 'asc' ? 'ascending' : 'descending')
    sorted?.setAttribute('data-dir', state.prSort.dir)
  }
  return head
}

function prNodes(wide: boolean): Node[] {
  const sections = visiblePrs()
  ids = sections.flatMap((section) => section.rows.map((row) => row.id))
  return sections.flatMap((section) => [
    createGroup(section.title, section.rows.length),
    ...section.rows.map((row) => (wide ? createTableRow(row, row.id === state.prSelected) : createCompactRow(row, row.id === state.prSelected))),
  ])
}

function inboxNodes(wide: boolean): Node[] {
  const { groups } = state.pr.inbox
  ids = groups.flatMap((group) => group.items.map((item) => item.id))
  return groups.flatMap((group) => [
    ...(group.label === '' ? [] : [createGroup(group.label, group.items.length)]),
    ...group.items.map((item) => (wide ? createInboxTableRow(item, item.id === state.inboxSelected) : createInboxCompactRow(item, item.id === state.inboxSelected))),
  ])
}

export function renderList(): void {
  const rows = byId('prs-rows')
  const head = byId('prs-head')
  const wide = state.mode === 'wide'
  const inbox = state.page === 'inbox'
  const nodes = inbox ? inboxNodes(wide) : prNodes(wide)
  const empty = emptyState(ids.length)
  rows.setAttribute('aria-label', inbox ? 'Notifications' : 'Pull requests')
  head.replaceChildren(...(wide && !empty ? [header(inbox ? 't-in-th' : 't-pr-th')] : []))
  rows.replaceChildren(...(empty ? [empty] : nodes))
  rows.querySelector('.is-selected')?.scrollIntoView({ block: 'nearest' })
}

const selection = (): string | null => (state.page === 'inbox' ? state.inboxSelected : state.prSelected)
const select = (id: string | null): void => (state.page === 'inbox' ? selectThread(id) : selectPr(id))

export function findPrRow(id: string): PrRow | undefined {
  return state.pr.pr.sections.flatMap((section) => section.rows).find((row) => row.id === id)
}

export function findThread(id: string): InboxItem | undefined {
  return state.pr.inbox.groups.flatMap((group) => group.items).find((item) => item.id === id)
}

function openSelected(inBrowser: boolean): void {
  const id = selection()
  if (id === null) return
  if (state.page === 'inbox') return openThread(id)
  const row = findPrRow(id)
  if (row) openPr(row, inBrowser)
}

function move(step: number): void {
  if (ids.length === 0) return
  const at = ids.indexOf(selection() ?? '')
  const next = at < 0 ? (step > 0 ? 0 : ids.length - 1) : Math.max(0, Math.min(ids.length - 1, at + step))
  select(ids[next]!)
}

function idAt(target: EventTarget | null): string | null {
  return (target as Element | null)?.closest<HTMLElement>('[data-id]')?.dataset.id ?? null
}

function openMenu(event: MouseEvent): void {
  const id = idAt(event.target)
  if (id === null) return
  event.preventDefault()
  select(id)
  if (state.page === 'inbox') {
    const item = findThread(id)
    if (item) showMenu(inboxRowMenu(item), event.clientX, event.clientY, runMenuCommand, `${item.repoLabel}${item.number === null ? '' : ` #${item.number}`}`)
    return
  }
  const row = findPrRow(id)
  if (row) showMenu(prRowMenu(row), event.clientX, event.clientY, runMenuCommand, `${row.repoLabel} #${row.number}`)
}

export function initList(): void {
  const rows = byId('prs-rows')
  rows.addEventListener('contextmenu', openMenu)
  rows.addEventListener('dblclick', (event) => {
    const id = idAt(event.target)
    if (id === null) return
    select(id)
    openSelected(false)
  })
  rows.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowDown') move(1)
    else if (event.key === 'ArrowUp') move(-1)
    else if (event.key === 'Enter') openSelected(event.metaKey || event.ctrlKey)
    else if (event.key === 'Escape') select(null)
    else return
    event.preventDefault()
  })
}
