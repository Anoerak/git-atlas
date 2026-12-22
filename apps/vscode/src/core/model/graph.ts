import type { RefBadge } from './ref.ts'

// through: a lane passing the row; in: top edge of lane `from` into the node at `to`; out: node at `from` down to lane `to`
export interface LaneSegment {
  kind: 'through' | 'in' | 'out'
  from: number
  to: number
  color: number
  dashed: boolean
  // The lane key of the commit this lane is heading for, so a focused branch can light up the lane it travels in.
  via: string
}

export interface RowLane {
  column: number
  color: number
  merge: boolean
  segments: LaneSegment[]
}

export interface WipSummary {
  staged: number
  changed: number
  untracked: number
}

export interface GraphRow {
  hash: string
  parents: string[]
  subject: string
  authorName: string
  // Hash of the author's email for the avatar lookup; empty when there is nothing to look up.
  avatar: string
  authorTime: number
  badges: RefBadge[]
  lane: RowLane
  wip: WipSummary | null
}

export interface GraphData {
  rows: GraphRow[]
  laneCount: number
  hasMore: boolean
  headHash: string | null
  headName: string | null
}

export interface GraphFilter {
  branches: 'all' | string[]
  remotes: boolean
  tags: boolean
  stashes: boolean
  // Follow only the first parent of each merge, which hides what was merged in. Absent means off.
  firstParent?: boolean
}

export const WIP_HASH = 'wip'
