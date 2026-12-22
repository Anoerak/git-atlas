// What merging `target` into `base` would do, worked out without touching the repository.
export interface MergePreviewData {
  // False when git is older than 2.38, which has no merge-tree --write-tree.
  supported: boolean
  base: string
  target: string
  conflicts: string[]
  // Why the preview could not be worked out, such as unrelated histories; the conflict fields are then empty.
  error: string | null
  // Commits that come in, newest first; incomingCount can be larger than the list.
  incoming: string[]
  incomingCount: number
  files: number
  additions: number
  deletions: number
  // The base is an ancestor of the target, so the merge can fast-forward.
  fastForward: boolean
  // Uncommitted files that the merge would also change.
  overlap: string[]
  // Paths with staged changes: git will not create a merge commit while the index differs from HEAD.
  staged: string[]
  uncommitted: number
}
