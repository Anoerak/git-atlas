import { prAction, selectPr, selectThread, setPage, setScope, showPr, sortBy } from './pr-flow.ts'
import type { PrSortKey } from '../../core/pr/view/pr-sort.ts'
import type { PrScope } from '../../core/pr/view/pr-scope.ts'
import type { PageName } from '../../core/protocol/messages.ts'
import { onAction } from '../dom/actions.ts'
import { runMenuCommand } from './menu-commands.ts'
import { showMenu } from '../render/context-menu.ts'
import { markDone, muteThread } from '../render/thread-done.ts'
import { chooseRepo } from '../render/prs-nav.ts'
import { closeFacets, clearPrFilters, openFacets, toggleFacet } from '../render/prs-facets.ts'
import type { FacetKey } from '../render/prs-facets.ts'
import { chooseInboxTab } from '../render/prs-tabs.ts'
import type { InboxTabId } from '../render/prs-tabs.ts'
import { openPr } from './pr-flow.ts'
import { findPrRow } from '../render/prs-list.ts'

const idOf = (element: HTMLElement): string => element.closest<HTMLElement>('[data-id]')?.dataset.id ?? ''

const SOURCES_MENU = [
  { label: 'Add a repository', command: { type: 'pr-run', action: { kind: 'addRepo' } } },
  { label: 'Find open repositories', command: { type: 'pr-run', action: { kind: 'detectRepos' } } },
  { label: 'Sign in again', separator: true, command: { type: 'pr-run', action: { kind: 'signInAgain' } } },
] as const

export function registerPrActions(): void {
  onAction('page', (element) => {
    closeFacets()
    setPage(element.dataset.page as PageName)
  })
  onAction('prs-refresh', () => void prAction({ kind: 'refresh' }))
  onAction('prs-menu', (element) => {
    const rect = element.getBoundingClientRect()
    showMenu([...SOURCES_MENU], rect.left, rect.bottom + 4, runMenuCommand, 'Pull requests')
  })
  onAction('prs-filter', (element) => openFacets(element))
  onAction('prs-facet', (element) => openFacets(element, [element.dataset.key as FacetKey]))
  onAction('prs-facet-toggle', (element) => toggleFacet(element.dataset.key as FacetKey, element.dataset.value ?? ''))
  onAction('prs-clear-filters', () => {
    clearPrFilters()
    closeFacets()
  })
  onAction('prs-sort', (element) => sortBy(element.dataset.key as PrSortKey))
  onAction('prs-nav', (element) => {
    const { kind, value } = element.dataset
    if (kind === 'scope') setScope(value as PrScope)
    else if (kind === 'tab') chooseInboxTab(value as InboxTabId)
    else if (kind === 'repo') chooseRepo(value ?? '')
  })
  onAction('prs-jump', (element) => {
    if (element.dataset.scope) setScope(element.dataset.scope as PrScope)
    if (element.dataset.tab) chooseInboxTab(element.dataset.tab as InboxTabId)
  })
  onAction('inbox-tab', (element) => chooseInboxTab(element.dataset.tab as InboxTabId))
  onAction('prs-done-all', () => void prAction({ kind: 'markAllRead' }))
  onAction('pr-select', (element) => selectPr(idOf(element)))
  onAction('in-select', (element) => selectThread(idOf(element)))
  onAction('in-done', (element) => void markDone(idOf(element)))
  onAction('in-read', (element) => void prAction({ kind: 'markRead', id: idOf(element) }))
  onAction('in-mute', (element) => void muteThread(idOf(element)))
  onAction('pr-chip', (element) => showPr(element.dataset.id ?? ''))
  onAction('pr-card-open', (element) => {
    const row = findPrRow(element.dataset.id ?? '')
    if (row) openPr(row, false)
  })
  onAction('pr-card-browser', (element) => {
    const row = findPrRow(element.dataset.id ?? '')
    if (row) openPr(row, true)
  })
}
