import type { BranchCardData, CommitCardData } from '../../core/model/tree.ts'
import { request } from '../rpc.ts'
import { state, watch } from '../state/store.ts'

const commits = new Map<string, Promise<CommitCardData>>()
const branches = new Map<string, Promise<BranchCardData>>()

// What a card showed may be out of date once the graph or the refs are loaded again.
export function initCards(): void {
  watch(['graph', 'repo'], () => commits.clear())
  watch(['refs', 'repo', 'status'], () => branches.clear())
}

function cached<T>(map: Map<string, Promise<T>>, key: string, load: () => Promise<T>): Promise<T> {
  const found = map.get(key)
  if (found) return found
  const promise = load()
  map.set(key, promise)
  promise.catch(() => map.delete(key))
  return promise
}

export function commitCard(hash: string): Promise<CommitCardData> {
  const repo = state.repo
  if (!repo) return Promise.reject(new Error('No repository is open.'))
  return cached(commits, hash, () => request('commitCard', { repo, hash }))
}

export function branchCard(name: string): Promise<BranchCardData> {
  const repo = state.repo
  if (!repo) return Promise.reject(new Error('No repository is open.'))
  return cached(branches, name, () => request('branchCard', { repo, name }))
}
