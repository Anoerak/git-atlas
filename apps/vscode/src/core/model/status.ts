import type { RebaseProgress } from './rebase.ts'

// M modified, A added, D deleted, R renamed, C copied, T type change, U untracked, X conflicted
export type ChangeStatus = 'M' | 'A' | 'D' | 'R' | 'C' | 'T' | 'U' | 'X'

export interface FileChange {
  path: string
  oldPath: string | null
  status: ChangeStatus
  additions: number | null
  deletions: number | null
}

export type OperationKind = 'merge' | 'rebase' | 'cherry-pick' | 'revert'

export interface StatusData {
  branch: string | null
  upstream: string | null
  ahead: number
  behind: number
  headHash: string | null
  operation: OperationKind | null
  // Where a rebase that stopped stands; null when none is in progress.
  rebase: RebaseProgress | null
  // Epoch milliseconds of the last fetch or pull, null if this clone never fetched.
  fetchedAt: number | null
  staged: FileChange[]
  changed: FileChange[]
  untracked: FileChange[]
  conflicted: FileChange[]
}

export function countChanges(status: StatusData): number {
  return status.staged.length + status.changed.length + status.untracked.length + status.conflicted.length
}
