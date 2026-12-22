import { relativeTime } from '../../core/format/time.ts'
import type { DateRange, SearchMode } from '../../core/model/search.ts'
import { SEARCH_NOTES, describeSearch } from '../../core/search/describe.ts'
import { setMode, setRange, setSearchText } from '../app/search.ts'
import { patchSearch } from '../app/search-run.ts'
import { byId, cloneTemplate, maybeSlot, setText } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { syncViewTabs } from './view-tabs.ts'

const CLOCK_REFRESH_MS = 30_000

function branchesLabel(): string {
  const branches = state.prefs.filter.branches
  if (branches === 'all') return 'All branches'
  return branches.length === 1 ? branches[0]! : `${branches.length} branches`
}

function setCount(host: HTMLElement, name: string, value: number): void {
  const element = maybeSlot(host, name)
  if (!element) return
  element.textContent = String(value)
  element.hidden = value === 0
}

function syncCounts(host: HTMLElement): void {
  const ahead = state.status?.ahead ?? 0
  const behind = state.status?.behind ?? 0
  setCount(host, 'ahead', ahead)
  setCount(host, 'behind', behind)
  host.querySelector('[data-action="push"]')?.classList.toggle('ui-button--active', ahead > 0)
  host.querySelector('[data-action="pull"]')?.classList.toggle('ui-button--active', behind > 0)
}

function syncFilters(host: HTMLElement): void {
  for (const toggle of host.querySelectorAll<HTMLElement>('[data-action="toggle-filter"]')) {
    const key = toggle.dataset.filter as 'remotes' | 'tags' | 'stashes'
    toggle.setAttribute('aria-pressed', String(state.prefs.filter[key]))
  }
  for (const label of host.querySelectorAll('[data-slot="branches"]')) label.textContent = branchesLabel()
}

function syncSearchBox(host: HTMLElement): void {
  const { text, mode, matchCase, regex, result } = state.search
  const input = maybeSlot<HTMLInputElement>(host, 'search')
  if (input && input.value !== text) input.value = text
  const select = maybeSlot<HTMLSelectElement>(host, 'search-mode')
  if (select) select.value = mode
  for (const chip of host.querySelectorAll<HTMLElement>('[data-action="search-mode"]')) chip.setAttribute('aria-pressed', String(chip.dataset.mode === mode))
  host.querySelector('[data-action="search-case"]')?.setAttribute('aria-pressed', String(matchCase))
  host.querySelector('[data-action="search-regex"]')?.setAttribute('aria-pressed', String(regex))
  const count = maybeSlot(host, 'search-count')
  if (count) count.textContent = result && !result.error ? `${result.hits.length}${result.truncated ? '+' : ''}` : ''
}

function syncSearchFilters(host: HTMLElement): void {
  const { author, path, range, mode, loading, result } = state.search
  const set = (name: string, text: string) => {
    const element = maybeSlot(host, name)
    if (element) element.textContent = text
  }
  set('filter-author', author ?? 'Author')
  set('filter-path', path ?? 'Any path')
  set('search-note', SEARCH_NOTES[mode])
  set('search-meta', describeSearch(result, state.graph?.rows.filter((row) => !row.wip).length ?? 0, loading))
  const select = maybeSlot<HTMLSelectElement>(host, 'search-range')
  if (select) select.value = range
}

function syncSearch(host: HTMLElement): void {
  const { open } = state.search
  for (const name of ['search-row', 'search-filters']) {
    const element = maybeSlot(host, name)
    if (element) element.hidden = !open
  }
  host.querySelector('[data-action="toggle-search"]')?.classList.toggle('ui-button--active', open)
  syncSearchBox(host)
  syncSearchFilters(host)
}

function syncFetched(host: HTMLElement): void {
  const fetched = maybeSlot(host, 'fetched')
  if (fetched) fetched.textContent = state.fetchedAt ? relativeTime(state.fetchedAt / 1000, Date.now(), 'short') : ''
}

function sync(host: HTMLElement): void {
  const repo = state.repos.find((item) => item.id === state.repo)
  setText(host, 'repo', repo?.name ?? 'No repository')
  syncCounts(host)
  syncFilters(host)
  syncSearch(host)
  syncFetched(host)
  syncViewTabs(host)
  host.querySelector('[data-action="toggle-settings"]')?.setAttribute('aria-pressed', String(state.settingsOpen))
  const { collapseRuns, separators, filter } = state.prefs
  for (const button of host.querySelectorAll('[data-action="view-options"]')) button.setAttribute('aria-pressed', String(collapseRuns || separators || filter.firstParent === true))
  for (const button of host.querySelectorAll<HTMLButtonElement>('[data-action="fetch"], [data-action="pull"], [data-action="push"]')) button.disabled = state.busy || !state.repo
}

export function initToolbar(): void {
  const host = byId('toolbar-host')
  const mount = () => {
    host.replaceChildren(cloneTemplate(state.mode === 'wide' ? 't-toolbar-wide' : 't-toolbar-sidebar'))
    host.querySelector<HTMLInputElement>('[data-slot="search"]')?.addEventListener('focus', () => {
      if (!state.search.open) patchSearch({ open: true })
    })
    host.querySelector<HTMLInputElement>('[data-slot="search"]')?.addEventListener('input', (event) => setSearchText((event.target as HTMLInputElement).value))
    maybeSlot<HTMLSelectElement>(host, 'search-mode')?.addEventListener('change', (event) => setMode((event.target as HTMLSelectElement).value as SearchMode))
    maybeSlot<HTMLSelectElement>(host, 'search-range')?.addEventListener('change', (event) => setRange((event.target as HTMLSelectElement).value as DateRange))
    sync(host)
  }
  watch(['mode'], mount)
  watch(['repo', 'repos', 'prefs', 'status', 'view', 'search', 'graph', 'fetchedAt', 'busy', 'settingsOpen'], () => sync(host))
  setInterval(() => syncFetched(host), CLOCK_REFRESH_MS)
  mount()
}
