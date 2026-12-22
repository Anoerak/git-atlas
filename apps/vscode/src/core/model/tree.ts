import type { CommitDetail } from './commit.ts'
import type { FileChange } from './status.ts'

// The hover card of a commit: its details, and where it can be reached from.
export interface CommitCardData {
  detail: CommitDetail
  files: FileChange[]
  authorAvatar: string
  // Short names of the refs that reach the commit.
  branches: string[]
  remotes: string[]
  tags: string[]
}

export type MergeCheck = 'self' | 'merged' | 'clean' | 'conflict' | 'unknown'

export interface UpstreamState {
  name: string
  ahead: number
  behind: number
  gone: boolean
}

// The hover card of a branch in the list. `name` is as the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
export interface BranchCardData {
  name: string
  kind: 'branch' | 'remote'
  current: boolean
  hash: string
  subject: string
  author: string
  time: number
  upstream: UpstreamState | null
  base: string | null
  baseAhead: number | null
  baseBehind: number | null
  // When its oldest commit that the base lacks was made; null when it has none.
  startedTime: number | null
  merge: MergeCheck
  conflicts: string[]
  // Only for the checked-out branch.
  local: { staged: number; changed: number; untracked: number; stashes: number } | null
  // Commits per two-day step over the last 14 days, oldest first.
  activity: number[]
  activityTotal: number
}

export const ACTIVITY_DAYS = 14
export const ACTIVITY_STEP_DAYS = 2
