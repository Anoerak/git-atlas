export interface PickFile {
  path: string
  additions: number | null
  deletions: number | null
  // Why the file cannot be applied; null when it applies cleanly.
  conflict: string | null
}

// What putting one commit on another branch would do, worked out on a copy without touching anything.
export interface PickPlan {
  // False when git is older than 2.40, which cannot build the result without a checkout.
  supported: boolean
  hash: string
  subject: string
  message: string
  merge: boolean
  target: string
  targetTip: string
  // The target is the checked-out branch, so a normal cherry-pick does the work.
  current: boolean
  alreadyHas: boolean
  // The result would be the tree the branch already has: the same change was put there before, so a second commit would be empty.
  empty: boolean
  // Conflicted files first.
  files: PickFile[]
  conflicts: string[]
  note: string | null
  uncommitted: number
  error: string | null
}
