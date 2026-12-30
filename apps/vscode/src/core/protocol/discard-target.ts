import type { FileChange } from '../model/status.ts'
import type { DiscardTarget } from './actions.ts'

// A file of the Changes or the Untracked group. In the working tree only `git add -N` makes git report A, R or C.
export function discardTarget(file: FileChange, untracked: boolean): DiscardTarget {
  const added = !untracked && (file.status === 'A' || file.status === 'R' || file.status === 'C')
  // A file renamed in the index and edited since carries the old name too, which is not to be restored.
  const oldPath = !untracked && file.status === 'R' ? file.oldPath : null
  return { path: file.path, untracked, added, oldPath }
}
