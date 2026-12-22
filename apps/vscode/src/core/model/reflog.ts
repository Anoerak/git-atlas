export type ReflogKind = 'commit' | 'amend' | 'merge' | 'pull' | 'rebase' | 'reset' | 'cherry-pick' | 'revert' | 'checkout' | 'other'

export interface ReflogEntry {
  hash: string
  // Unix seconds.
  time: number
  // What git wrote, such as "commit: Fix the bug".
  subject: string
  kind: ReflogKind
  // The branch HEAD was on after this entry; null while HEAD was detached, as it is during a rebase.
  branch: string | null
  // The checked-out branch can be put back to this entry.
  restorable: boolean
}

// soft keeps the undone changes staged, keep puts the files back too, checkout switches back to where HEAD was.
export type UndoMode = 'soft' | 'keep' | 'checkout'

export interface UndoPlan {
  mode: UndoMode
  title: string
  detail: string
  // Where HEAD ends up; for a checkout, the commit to detach at when `ref` no longer exists.
  hash: string
  // The branch a checkout goes back to; null when HEAD was detached.
  ref: string | null
}

export interface ReflogData {
  // The checked-out branch; null when HEAD is detached.
  branch: string | null
  entries: ReflogEntry[]
  undo: UndoPlan | null
  // Why there is nothing to undo.
  undoReason: string | null
}

export const REFLOG_LIMIT = 200
