import { WIP_HASH } from '../../core/model/graph.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { showNotice } from './notices.ts'
import { loadPins } from './pins-flow.ts'
import { runSearch } from './search-run.ts'

// A response is dropped when a newer request of the same kind was sent after it.
const sequence = { graph: 0, refs: 0, status: 0, commit: 0, compare: 0, preview: 0 }

function report(error: unknown): void {
  showNotice('error', error instanceof Error ? error.message : String(error))
}

export async function loadCommit(hash: string): Promise<void> {
  const repo = state.repo
  if (!repo || hash === WIP_HASH) return
  const seq = ++sequence.commit
  try {
    const commit = await request('commit', { repo, hash })
    if (seq === sequence.commit && state.selected === hash) update({ commit })
  } catch (error) {
    if (seq === sequence.commit) report(error)
  }
}

export function selectCommit(hash: string): void {
  if (state.selected === hash) return
  update({ selected: hash, commit: null })
  void loadCommit(hash)
}

// Keeps the selection when the commit is still listed, otherwise falls back to HEAD.
function reconcileSelection(): void {
  const graph = state.graph
  if (!graph) return
  const stillThere = state.selected !== null && graph.rows.some((row) => row.hash === state.selected)
  // A search result older than the loaded graph stays selected while the search is open.
  const pinned = state.search.open && state.selected !== null
  if (stillThere || pinned) {
    if (state.selected !== WIP_HASH) void loadCommit(state.selected!)
    return
  }
  const fallback = graph.headHash && graph.rows.some((row) => row.hash === graph.headHash) ? graph.headHash : graph.rows.find((row) => !row.wip)?.hash ?? null
  update({ selected: fallback, commit: null })
  if (fallback) void loadCommit(fallback)
}

export async function loadGraph(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const seq = ++sequence.graph
  try {
    const graph = await request('graph', { repo, filter: state.prefs.filter, limit: state.limit })
    if (seq !== sequence.graph) return
    update({ graph })
    reconcileSelection()
  } catch (error) {
    if (seq === sequence.graph) report(error)
  }
}

export async function loadRefs(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const seq = ++sequence.refs
  try {
    const refs = await request('refs', { repo })
    if (seq === sequence.refs) update({ refs })
  } catch (error) {
    if (seq === sequence.refs) report(error)
  }
}

export async function loadStatus(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const seq = ++sequence.status
  try {
    const status = await request('status', { repo })
    if (seq === sequence.status) update({ status, fetchedAt: status.fetchedAt })
  } catch (error) {
    if (seq === sequence.status) report(error)
  }
}

// The banner of Compare: what merging the compared branch into the base would do. It is not shown against the working tree.
async function loadComparePreview(repo: string, base: string, target: string): Promise<void> {
  const seq = ++sequence.preview
  try {
    const preview = await request('mergePreview', { repo, base, target })
    if (seq === sequence.preview && state.compare.base === base && state.compare.target === target) update({ compare: { ...state.compare, preview } })
  } catch {
    // The banner is a bonus; the compare itself reports real errors.
  }
}

export async function loadCompare(): Promise<void> {
  const { base, target, mode } = state.compare
  const repo = state.repo
  if (!repo || !base || !target) return
  const seq = ++sequence.compare
  update({ compare: { ...state.compare, loading: true, preview: null } })
  if (mode !== 'working-tree' && base !== target) void loadComparePreview(repo, base, target)
  try {
    const data = await request('compare', { repo, base, target, mode })
    if (seq === sequence.compare) update({ compare: { ...state.compare, data, loading: false } })
  } catch (error) {
    if (seq !== sequence.compare) return
    update({ compare: { ...state.compare, data: null, preview: null, loading: false } })
    report(error)
  }
}

export async function refreshAll(): Promise<void> {
  await Promise.all([loadGraph(), loadRefs(), loadStatus(), loadPins(), state.compare.data ? loadCompare() : Promise.resolve(), runSearch()])
}

export function resetForRepo(repo: string | null): void {
  update({
    repo,
    graph: null,
    refs: null,
    status: null,
    selected: null,
    commit: null,
    pins: [],
    focus: null,
    expandedRuns: [],
    limit: state.settings.pageSize,
    compare: { base: null, target: null, mode: state.compare.mode, data: null, loading: false, preview: null },
    search: { ...state.search, ran: null, result: null, loading: false },
  })
}
