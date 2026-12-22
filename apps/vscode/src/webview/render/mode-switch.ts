import type { PageName } from '../../core/protocol/messages.ts'
import { byId, cloneTemplate, setIcon, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'

const PAGES: readonly { page: PageName; label: string; short: string; icon: string }[] = [
  { page: 'git', label: 'Git', short: 'Git', icon: 'graph' },
  { page: 'prs', label: 'Pull requests', short: 'PRs', icon: 'pr' },
  { page: 'inbox', label: 'Inbox', short: 'Inbox', icon: 'inbox' },
]

// What waits for the user on a page: the pull requests that need them, the unread notifications.
function countOf(page: PageName): number {
  if (page === 'prs') return state.pr.pr.scopes.need
  if (page === 'inbox') return state.pr.inbox.unread
  return 0
}

// Full names where the strip is wide; "PRs" in the branch column, the navigation and a narrow side bar.
const roomy = (): boolean => state.mode === 'sidebar' && state.width >= 440

export function createModeSwitch(): HTMLElement {
  const host = document.createElement('div')
  host.className = 'ui-modes'
  host.setAttribute('role', 'tablist')
  host.setAttribute('aria-label', 'Page')
  for (const item of PAGES) {
    const button = cloneTemplate('t-mode')
    const active = state.page === item.page
    const count = countOf(item.page)
    button.dataset.page = item.page
    button.classList.toggle('is-active', active)
    button.setAttribute('aria-selected', String(active))
    setIcon(button.querySelector('.ui-icon')!, item.icon)
    button.querySelector('.ui-mode__label')!.textContent = roomy() ? item.label : item.short
    const badge = button.querySelector<HTMLElement>('.ui-mode__count')!
    badge.hidden = count === 0
    badge.textContent = String(count)
    button.title = count > 0 ? `${item.label}: ${count} ${item.page === 'prs' ? 'need you' : 'unread'}` : item.label
    host.append(button)
  }
  return host
}

// The switch sits at the top of the page in the side bar, and at the top of the branch column in an editor tab.
export function initModeSwitch(): void {
  const fill = () => {
    for (const id of ['mode-strip', 'refs-mode']) byId(id).replaceChildren(createModeSwitch())
  }
  watch(['page', 'pr', 'mode', 'width'], fill)
  fill()
}
