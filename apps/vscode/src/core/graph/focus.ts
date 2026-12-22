import type { GraphRow } from '../model/graph.ts'
import { WIP_HASH } from '../model/graph.ts'
import type { RefsData } from '../model/ref.ts'
import { laneKey } from './lane-key.ts'

export const BASE_NAMES = ['main', 'master', 'develop', 'trunk']

// The commits reachable from `start` among the loaded rows, following every parent.
export function reachable(rows: GraphRow[], start: string): Set<string> {
  const byHash = new Map(rows.map((row) => [row.hash, row]))
  const seen = new Set<string>()
  const stack = [start]
  for (let hash = stack.pop(); hash !== undefined; hash = stack.pop()) {
    const row = byHash.get(hash)
    if (!row || seen.has(hash)) continue
    seen.add(hash)
    stack.push(...row.parents)
  }
  return seen
}

// The tip of the main branch: the local branch with a common name, which is what a branch is measured against.
export function baseTip(refs: RefsData): { name: string; hash: string } | null {
  for (const name of BASE_NAMES) {
    const branch = refs.branches.find((ref) => ref.name === name)
    if (branch) return { name, hash: branch.hash }
  }
  return null
}

// The commits that belong to a branch alone: what it has and the main branch does not. The main branch itself, and a branch
// with nothing of its own, light up along their first parents instead.
export function focusSet(rows: GraphRow[], tip: string, base: string | null, isCurrent: boolean): Set<string> {
  const set = new Set<string>()
  if (base && base !== tip) {
    for (const hash of reachable(rows, tip)) set.add(hash)
    for (const hash of reachable(rows, base)) set.delete(hash)
    if (set.size === 0) set.add(tip)
  } else {
    const byHash = new Map(rows.map((row) => [row.hash, row]))
    for (let row = byHash.get(tip); row && !set.has(row.hash); row = byHash.get(row.parents[0] ?? '')) set.add(row.hash)
  }
  if (isCurrent && rows[0]?.wip) set.add(WIP_HASH)
  return set
}

export const focusKeys = (hashes: ReadonlySet<string>): Set<string> => new Set([...hashes].map(laneKey))
