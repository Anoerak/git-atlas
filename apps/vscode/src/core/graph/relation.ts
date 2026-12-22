import type { GraphRow } from '../model/graph.ts'
import { reachable } from './focus.ts'

export type Relation = { kind: 'same' } | { kind: 'forward'; count: number } | { kind: 'back'; count: number } | { kind: 'diverged' }

// How moving a branch from its tip to another commit would look, judged from the rows that are loaded; null when one of them is not.
export function relate(rows: GraphRow[], tip: string, target: string): Relation | null {
  if (tip === target) return { kind: 'same' }
  if (!rows.some((row) => row.hash === tip) || !rows.some((row) => row.hash === target)) return null
  const fromTip = reachable(rows, tip)
  const fromTarget = reachable(rows, target)
  if (fromTarget.has(tip)) return { kind: 'forward', count: [...fromTarget].filter((hash) => !fromTip.has(hash)).length }
  if (fromTip.has(target)) return { kind: 'back', count: [...fromTip].filter((hash) => !fromTarget.has(hash)).length }
  return { kind: 'diverged' }
}
