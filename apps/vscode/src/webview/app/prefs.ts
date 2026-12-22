import type { GraphFilter } from '../../core/model/graph.ts'
import type { Prefs } from '../../core/model/repo.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { loadGraph } from './loader.ts'
import { refsAreCollapsed } from './refs-state.ts'
import { runSearch } from './search-run.ts'

export function saveFilter(filter: GraphFilter): void {
  const prefs = { ...state.prefs, filter }
  update({ prefs })
  void request('savePrefs', { prefs })
  void loadGraph()
  void runSearch()
}

export function toggleFilter(key: 'remotes' | 'tags' | 'stashes'): void {
  saveFilter({ ...state.prefs.filter, [key]: !state.prefs.filter[key] })
}

export function toggleFirstParent(): void {
  saveFilter({ ...state.prefs.filter, firstParent: !state.prefs.filter.firstParent })
}

// Hides or shows the refs navigator and remembers the choice, so the width stops deciding.
export function toggleRefs(): void {
  savePrefsPatch({ refsCollapsed: !refsAreCollapsed() })
}

// Changes some view preferences and saves them for the workspace. The repository fields are kept by the host.
export function savePrefsPatch(patch: Partial<Prefs>): void {
  const prefs = { ...state.prefs, ...patch }
  update({ prefs })
  void request('savePrefs', { prefs })
}

function allBranchNames(): string[] {
  return [...(state.refs?.branches ?? []), ...(state.refs?.remotes ?? [])].map((ref) => ref.name)
}

export function isBranchVisible(name: string): boolean {
  const branches = state.prefs.filter.branches
  return branches === 'all' || branches.includes(name)
}

// The eye on a branch in the navigator: hides it from the graph or shows it again.
export function toggleBranchVisibility(name: string): void {
  const all = allBranchNames()
  const visible = new Set(all.filter(isBranchVisible))
  if (visible.has(name)) visible.delete(name)
  else visible.add(name)
  saveFilter({ ...state.prefs.filter, branches: visible.size === all.length ? 'all' : [...visible] })
}

export async function pickBranches(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const branches = state.prefs.filter.branches
  const selected = Array.isArray(branches) ? branches : []
  const picked = await request('pick', { repo, request: { kind: 'branches', selected } })
  if (!Array.isArray(picked)) return
  saveFilter({ ...state.prefs.filter, branches: picked.length === 0 ? 'all' : picked })
}
