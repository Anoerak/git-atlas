import type { SearchQuery } from '../../core/model/search.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import type { SearchState } from '../state/app-state.ts'
import { showNotice } from './notices.ts'

const DEBOUNCE_MS = 250

let sequence = 0
let timer: ReturnType<typeof setTimeout> | undefined

export function patchSearch(change: Partial<SearchState>): void {
  update({ search: { ...state.search, ...change } })
}

export function currentQuery(): SearchQuery {
  const { text, mode, matchCase, regex, author, range, path } = state.search
  return { text: text.trim(), mode, matchCase, regex, author, range, path, scope: state.prefs.filter }
}

// Stops what is pending or in flight; an answer that arrives later is dropped.
export function cancelSearch(): void {
  clearTimeout(timer)
  sequence += 1
}

export async function runSearch(): Promise<void> {
  clearTimeout(timer)
  const repo = state.repo
  if (!repo || !state.search.open) return
  const query = currentQuery()
  const seq = ++sequence
  if (query.text === '') {
    patchSearch({ ran: null, result: null, loading: false })
    return
  }
  patchSearch({ loading: true })
  try {
    const result = await request('search', { repo, query })
    if (seq === sequence) patchSearch({ ran: query, result, loading: false })
  } catch (error) {
    if (seq !== sequence) return
    patchSearch({ loading: false })
    showNotice('error', error instanceof Error ? error.message : String(error))
  }
}

// Typing waits a moment so that each key does not start a search of the whole history.
export function runSearchSoon(): void {
  clearTimeout(timer)
  timer = setTimeout(() => void runSearch(), DEBOUNCE_MS)
}
