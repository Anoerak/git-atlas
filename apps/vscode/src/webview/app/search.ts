import { SEARCH_MODES } from '../../core/model/search.ts'
import type { DateRange, SearchMode } from '../../core/model/search.ts'
import { selectRowByHash } from '../render/graph-list.ts'
import { request } from '../rpc.ts'
import { state } from '../state/store.ts'
import { selectCommit } from './loader.ts'
import { revealCommit } from './reveal.ts'
import { cancelSearch, patchSearch, runSearch, runSearchSoon } from './search-run.ts'

function searchInput(): HTMLInputElement | null {
  return document.querySelector<HTMLInputElement>('[data-slot="search"]')
}

export function focusSearch(): void {
  patchSearch({ open: true })
  requestAnimationFrame(() => {
    const input = searchInput()
    input?.focus()
    input?.select()
  })
}

// Closing keeps the chosen commit selected and brings it into view in the graph.
export function closeSearch(): void {
  cancelSearch()
  patchSearch({ open: false, text: '', ran: null, result: null, loading: false })
  const hash = state.selected
  requestAnimationFrame(() => {
    if (hash && state.graph?.rows.some((row) => row.hash === hash)) selectRowByHash(hash)
    document.getElementById('graph-scroll')?.focus()
  })
}

export function toggleSearch(): void {
  if (state.search.open) closeSearch()
  else focusSearch()
}

export function setSearchText(text: string): void {
  patchSearch({ text })
  runSearchSoon()
}

export function setMode(mode: SearchMode): void {
  if (!SEARCH_MODES.includes(mode)) return
  patchSearch({ mode })
  void runSearch()
}

export function toggleCase(): void {
  patchSearch({ matchCase: !state.search.matchCase })
  void runSearch()
}

export function toggleRegex(): void {
  patchSearch({ regex: !state.search.regex })
  void runSearch()
}

export function setRange(range: DateRange): void {
  patchSearch({ range })
  void runSearch()
}

async function askFilter(prompt: string, value: string | null, placeHolder: string): Promise<string | null | undefined> {
  const repo = state.repo
  if (!repo) return undefined
  const answer = await request('pick', { repo, request: { kind: 'text', prompt, value: value ?? '', placeHolder } })
  return typeof answer === 'string' ? (answer === '' ? null : answer) : undefined
}

export async function pickAuthor(): Promise<void> {
  const author = await askFilter('Only commits by this author', state.search.author, 'Name or email')
  if (author === undefined) return
  patchSearch({ author })
  void runSearch()
}

export async function pickPath(): Promise<void> {
  const path = await askFilter('Only commits that touch this path', state.search.path, 'Folder or file, such as src/auth')
  if (path === undefined) return
  patchSearch({ path })
  void runSearch()
}

// The arrow keys walk the results from the search box; the detail follows.
export function moveHit(step: number): void {
  const hits = state.search.result?.hits ?? []
  if (hits.length === 0) return
  const from = hits.findIndex((hit) => hit.hash === state.selected)
  const next = from < 0 ? (step > 0 ? 0 : hits.length - 1) : Math.min(Math.max(from + step, 0), hits.length - 1)
  selectCommit(hits[next]!.hash)
}

export function revealSelectedHit(): void {
  if (state.selected) void revealCommit(state.selected)
}
