import type { MergeableState, ReviewState } from './pull-request.ts'

export type CheckStatus = 'passed' | 'failed' | 'running' | 'queued'

export interface CheckItem {
  name: string
  status: CheckStatus
  startedAt: string | undefined
  completedAt: string | undefined
  // The run or the status page on GitHub.
  url: string | undefined
}

export type FileStatus = 'A' | 'D' | 'R' | 'C' | 'M' | 'T'

export interface ChangedFile {
  path: string
  status: FileStatus
  additions: number
  deletions: number
}

export type PullState = 'open' | 'merged' | 'closed'
export type ReviewerState = 'requested' | 'approved' | 'changesRequested' | 'commented' | 'dismissed'

export interface Reviewer {
  login: string
  // The full name when there is one, the login otherwise.
  label: string
  state: ReviewerState
}

// What the details and the pull request page show beyond a search result; read when a pull request is selected.
export interface PullDetail {
  repo: string
  number: number
  title: string
  url: string
  state: PullState
  isDraft: boolean
  author: string
  createdAt: string
  updatedAt: string
  branch: string
  base: string
  additions: number
  deletions: number
  changedFiles: number
  review: ReviewState
  mergeable: MergeableState
  reviewers: Reviewer[]
  checks: CheckItem[]
  // As many as were read; a pull request with more says so through `changedFiles`.
  files: ChangedFile[]
}

export interface CheckTally {
  passed: number
  failed: number
  running: number
  queued: number
}

export function tallyChecks(checks: readonly CheckItem[]): CheckTally {
  const tally: CheckTally = { passed: 0, failed: 0, running: 0, queued: 0 }
  for (const check of checks) tally[check.status] += 1
  return tally
}

// 1m 12s for a finished check, the time so far for a running one, nothing for one that has not started.
export function checkDuration(check: CheckItem, nowMs: number): string | undefined {
  const start = check.startedAt ? Date.parse(check.startedAt) : Number.NaN
  if (Number.isNaN(start)) return undefined
  const finished = check.completedAt ? Date.parse(check.completedAt) : Number.NaN
  const end = Number.isNaN(finished) ? (check.status === 'running' ? nowMs : Number.NaN) : finished
  if (Number.isNaN(end)) return undefined
  // A skipped check can be stamped as finished before it started.
  const seconds = Math.max(0, Math.round((end - start) / 1000))
  return seconds >= 60 ? `${Math.floor(seconds / 60)}m ${seconds % 60}s` : `${seconds}s`
}
