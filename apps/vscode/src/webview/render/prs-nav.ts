import type { PrScope } from '../../core/pr/view/pr-scope.ts'
import { prAction, changePrView, changeInboxView } from '../app/pr-flow.ts'
import { byId, cloneTemplate, setIcon } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { createModeSwitch } from './mode-switch.ts'
import { createSection, iconButton } from './section.ts'
import { inboxTabs } from './prs-tabs.ts'

function item(icon: string, label: string, count: number, active: boolean, data: { kind: string; value: string }): HTMLElement {
  const element = cloneTemplate('t-prs-nav-item')
  setIcon(element.querySelector('.ui-icon')!, icon)
  element.querySelector('.ui-nav-item__label')!.textContent = label
  element.querySelector('.ui-prnav__count')!.textContent = count > 0 ? String(count) : ''
  element.classList.toggle('is-active', active)
  element.dataset.kind = data.kind
  element.dataset.value = data.value
  return element
}

const SCOPES: readonly { id: PrScope; label: string; icon: string }[] = [
  { id: 'need', label: 'Needs you', icon: 'bell' },
  { id: 'mine', label: 'Yours', icon: 'user' },
  { id: 'drafts', label: 'Drafts', icon: 'pr-draft' },
  { id: 'all', label: 'All open', icon: 'list' },
]

const TAB_ICON = { unread: 'inbox', participating: 'user', all: 'list' } as const

function repoItems(): HTMLElement[] {
  const inbox = state.page === 'inbox'
  const facets = inbox ? state.pr.inbox.facets.repos : state.pr.pr.repos
  const chosen = inbox ? state.pr.inbox.view.repos : state.pr.pr.view.repos
  return facets.map((facet) => item('folder', facet.label, facet.count, chosen.includes(facet.value), { kind: 'repo', value: facet.value }))
}

// One repository at a time from the navigation; the filter chip allows several.
export function chooseRepo(value: string): void {
  const inbox = state.page === 'inbox'
  const chosen = inbox ? state.pr.inbox.view.repos : state.pr.pr.view.repos
  const next = chosen.length === 1 && chosen[0] === value ? [] : [value]
  if (inbox) void changeInboxView({ repos: next })
  else void changePrView({ repos: next })
}

// The left column of an editor tab: the page switch, the groups, and the repositories.
export function renderNav(): void {
  const nav = byId('prs-nav')
  if (state.mode !== 'wide') return nav.replaceChildren()
  const inbox = state.page === 'inbox'
  const groups = inbox
    ? inboxTabs().map((tab) => item(TAB_ICON[tab.id], tab.label, tab.count, tab.active, { kind: 'tab', value: tab.id }))
    : SCOPES.map((scope) => item(scope.icon, scope.label, state.pr.pr.scopes[scope.id], state.prScope === scope.id, { kind: 'scope', value: scope.id }))
  const list = document.createElement('div')
  list.className = 'ui-prs__navlist'
  list.append(...groups)
  const repos = repoItems()
  const section = createSection({
    id: 'prs-repos',
    title: 'Repositories',
    count: repos.length,
    body: repos,
    tools: inbox ? [] : [iconButton('plus', 'Add a repository', () => void prAction({ kind: 'addRepo' }))],
    template: 't-nav-section',
  })
  nav.replaceChildren(createModeSwitch(), list, ...section.nodes)
}
