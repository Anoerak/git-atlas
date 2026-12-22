import { DEFAULT_VIEW } from '../../core/pr/model/notification-view.ts'
import type { GroupBy, NotificationView } from '../../core/pr/model/notification-view.ts'
import { DEFAULT_PR_VIEW } from '../../core/pr/model/pr-view.ts'
import type { PrView } from '../../core/pr/model/pr-view.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { changeInboxView, changePrView } from '../app/pr-flow.ts'
import { state, watch } from '../state/store.ts'
import { clearFloating, placeFloating } from './floating.ts'

export type FacetKey = 'reviews' | 'checks' | 'repos' | 'authors' | 'reasons' | 'types' | 'groupBy'

const TITLES: Record<FacetKey, string> = { reviews: 'Review', checks: 'Checks', repos: 'Repository', authors: 'Author', reasons: 'Reason', types: 'Type', groupBy: 'Group by' }
export const PR_KEYS: readonly FacetKey[] = ['repos', 'authors', 'reviews', 'checks']
export const INBOX_KEYS: readonly FacetKey[] = ['reasons', 'types', 'repos', 'groupBy']
const POPOVER = '.ui-facetpop'

// Not a filter: one of these is always chosen, and the rows have no count.
const GROUPINGS: { value: GroupBy; label: string }[] = [
  { value: 'date', label: 'Day' },
  { value: 'repository', label: 'Repository' },
  { value: 'none', label: 'No grouping' },
]

interface Source {
  facets: { value: string; label: string; count: number }[]
  chosen: readonly string[]
}

function sourceOf(key: FacetKey): Source {
  const { pr, inbox } = state.pr
  const inboxPage = state.page === 'inbox'
  switch (key) {
    case 'reviews':
      return { facets: pr.facets.reviews, chosen: pr.view.reviews }
    case 'checks':
      return { facets: pr.facets.checks, chosen: pr.view.checks }
    case 'authors':
      return { facets: pr.facets.authors, chosen: pr.view.authors }
    case 'reasons':
      return { facets: inbox.facets.reasons, chosen: inbox.view.reasons }
    case 'types':
      return { facets: inbox.facets.types, chosen: inbox.view.types }
    case 'groupBy':
      return { facets: GROUPINGS.map((item) => ({ ...item, count: -1 })), chosen: [inbox.view.groupBy] }
    case 'repos':
      return inboxPage ? { facets: inbox.facets.repos, chosen: inbox.view.repos } : { facets: pr.facets.repos, chosen: pr.view.repos }
  }
}

// What the chip says: all, the one chosen, or how many.
export function chipValue(key: FacetKey): string {
  const { facets, chosen } = sourceOf(key)
  if (chosen.length === 0) return 'All'
  if (chosen.length > 1) return `${chosen.length} chosen`
  return facets.find((item) => item.value === chosen[0])?.label ?? chosen[0]!
}

export const chipTitle = (key: FacetKey): string => TITLES[key]

// A chip stands out when it narrows the list, or groups it other than by day.
export const chipActive = (key: FacetKey): boolean => (key === 'groupBy' ? state.pr.inbox.view.groupBy !== DEFAULT_VIEW.groupBy : chipValue(key) !== 'All')

export function setFacet(key: FacetKey, values: string[]): void {
  if (state.page === 'inbox') void changeInboxView({ [key]: values } as Partial<NotificationView>)
  else void changePrView({ [key]: values } as Partial<PrView>)
}

export function toggleFacet(key: FacetKey, value: string): void {
  if (key === 'groupBy') {
    void changeInboxView({ groupBy: value as GroupBy })
    return
  }
  const { chosen } = sourceOf(key)
  setFacet(key, chosen.includes(value) ? chosen.filter((item) => item !== value) : [...chosen, value])
}

export function clearPrFilters(): void {
  if (state.page === 'inbox') void changeInboxView({ reasons: [], types: [], repos: [] })
  else void changePrView({ ...DEFAULT_PR_VIEW })
}

let open: { element: HTMLElement; anchor: HTMLElement; keys: readonly FacetKey[] } | null = null

function fill(element: HTMLElement, keys: readonly FacetKey[]): void {
  const groups = slot(element, 'groups')
  groups.replaceChildren(
    ...keys.map((key) => {
      const group = cloneTemplate('t-facet-group')
      slot(group, 'title').textContent = TITLES[key]
      const { facets, chosen } = sourceOf(key)
      slot(group, 'rows').append(
        ...facets.map((item) => {
          const row = cloneTemplate('t-facet-row')
          row.dataset.key = key
          row.dataset.value = item.value
          row.setAttribute('aria-checked', String(chosen.includes(item.value)))
          row.querySelector('.ui-facetrow__label')!.textContent = item.label
          row.querySelector('.ui-facetrow__count')!.textContent = item.count < 0 ? '' : String(item.count)
          return row
        }),
      )
      return group
    }),
  )
}

export function closeFacets(): void {
  open = null
  clearFloating(POPOVER)
}

export function openFacets(anchor: HTMLElement, keys: readonly FacetKey[] = state.page === 'inbox' ? INBOX_KEYS : PR_KEYS): void {
  const again = open?.anchor === anchor
  closeFacets()
  if (again) return
  const element = cloneTemplate('t-facet-pop')
  fill(element, keys)
  const rect = anchor.getBoundingClientRect()
  placeFloating(element, rect, rect.left)
  open = { element, anchor, keys }
}

// Closes on a click elsewhere or Escape; follows the data while it is open.
export function initFacets(): void {
  document.addEventListener('mousedown', (event) => {
    const target = event.target as Node
    if (open && !open.element.contains(target) && !open.anchor.contains(target)) closeFacets()
  })
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && open) closeFacets()
  })
  watch(['pr', 'page'], () => {
    if (!open) return
    if (!open.anchor.isConnected) closeFacets()
    else fill(open.element, open.keys)
  })
}
