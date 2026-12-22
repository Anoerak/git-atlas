// A branch with no commit for this many days counts as stale.
export const STALE_DAYS = 90

export interface HealthBranch {
  fullName: string
  // As the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
  name: string
  kind: 'branch' | 'remote'
  remote: string | null
  hash: string
  time: number
  author: string
  // Commits the branch has that the base does not, and the other way round; null when git cannot count them.
  ahead: number | null
  behind: number | null
  upstream: string | null
  // Every commit of the branch is in the base.
  merged: boolean
  // The remote branch this one tracked has been deleted.
  gone: boolean
  stale: boolean
  // A local branch with commits the base does not have, and no remote branch to hold them.
  localOnly: boolean
  // Why the branch cannot be deleted from here; null when it can.
  protectedReason: string | null
}

export interface HealthData {
  // The ref the branches are compared with, such as origin/main; null when the repository has no main branch.
  base: string | null
  staleDays: number
  branches: HealthBranch[]
}

// What the delete action needs to know about each branch the dialog ticked.
export interface DeleteItem {
  name: string
  hash: string
  remote: string | null
  // The branch has commits the base does not.
  unmerged: boolean
}
