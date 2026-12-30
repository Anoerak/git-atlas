import type { DeleteItem } from '../model/health.ts'
import type { PlanStep, RebaseOptions } from '../model/rebase.ts'

export type ResetMode = 'soft' | 'mixed' | 'hard'
export type CheckoutKind = 'branch' | 'remote' | 'tag' | 'commit'

// A file the person asked to throw away: what is lost depends on how git knows it.
export interface DiscardTarget {
  path: string
  untracked: boolean
  // Added with `git add -N`, or the new name of such a rename or copy: there is no content to go back to.
  added: boolean
  // The name a renamed file goes back to.
  oldPath: string | null
}

// Everything the webview can ask the host to do. Prompts and confirmations happen in the host.
export type AtlasAction =
  | { kind: 'fetch' }
  | { kind: 'pull' }
  | { kind: 'push' }
  | { kind: 'checkout'; ref: string; refKind: CheckoutKind }
  | { kind: 'createBranch'; from: string }
  | { kind: 'renameBranch'; name: string }
  | { kind: 'deleteBranch'; name: string; remote: string | null }
  // `mode` comes from the merge dialog; without it the host asks.
  | { kind: 'merge'; ref: string; mode?: 'ff' | 'no-ff' }
  | { kind: 'rebase'; onto: string }
  // Starts `git rebase -i` with the plan of the rebase editor as its todo; `head` is the tip the plan was made for.
  | { kind: 'rebaseRun'; onto: string; label: string; head: string; steps: PlanStep[]; options: RebaseOptions }
  | { kind: 'cherryPick'; hash: string; merge: boolean }
  // Puts a commit on another branch without checking it out; `record` adds the original hash to the message.
  | { kind: 'pickOnto'; hash: string; target: string; record: boolean; checkout: boolean }
  | { kind: 'moveBranch'; branch: string; hash: string }
  | { kind: 'revert'; hash: string; merge: boolean }
  | { kind: 'reset'; hash: string; mode: ResetMode }
  // Undoes the newest move of HEAD that the reflog describes; the host says what it does and asks first.
  | { kind: 'undo' }
  // Puts the checked-out branch back to a commit from the reflog.
  | { kind: 'restore'; hash: string }
  // Deletes the branches ticked in the branch health dialog, after one question; `base` is the ref they were compared with.
  | { kind: 'deleteBranches'; items: DeleteItem[]; base: string | null }
  | { kind: 'createTag'; at: string }
  | { kind: 'deleteTag'; name: string }
  | { kind: 'pushTag'; name: string }
  | { kind: 'stash' }
  | { kind: 'stashApply'; ref: string }
  | { kind: 'stashPop'; ref: string }
  | { kind: 'stashDrop'; ref: string }
  | { kind: 'stage'; paths: string[] }
  | { kind: 'unstage'; paths: string[] }
  | { kind: 'discard'; files: DiscardTarget[] }
  | { kind: 'unstageAll' }
  | { kind: 'commit'; message: string; amend: boolean }
  | { kind: 'continueOperation' }
  | { kind: 'abortOperation' }
  // Leaves out the commit a stopped rebase, cherry-pick or revert is on.
  | { kind: 'skipOperation' }
  | { kind: 'copy'; text: string }
  | { kind: 'copyMessage'; hash: string }
  | { kind: 'openFile'; path: string }
  | { kind: 'openUrl'; hash: string }
  | { kind: 'openMarkdown'; text: string }

export interface ActionResult {
  ok: boolean
  message: string | null
  // Git printed more than the message shows (a hook's report, for one); the full text is in the Git Atlas output.
  output?: boolean
  // The action left a merge, rebase or similar in progress, which the Changes tab continues or aborts.
  stopped?: boolean
}
