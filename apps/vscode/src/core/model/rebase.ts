import type { RefBadge } from './ref.ts'

export type RebaseAction = 'pick' | 'reword' | 'edit' | 'squash' | 'fixup' | 'drop'

// `merge` is a merge commit and `upstream` one whose change the base already has under another hash; git replays neither.
export type RebaseKind = 'pick' | 'merge' | 'upstream'

export interface RebaseCommit {
  hash: string
  subject: string
  body: string
  authorName: string
  authorEmail: string
  authorTime: number
  avatar: string
  kind: RebaseKind
  // The branch's upstream already has it, so changing it means a force push.
  pushed: boolean
  files: number
  additions: number
  deletions: number
  badges: RefBadge[]
}

// What the editor needs to start: the commits of the branch above the base, newest first.
export interface RebaseSource {
  branch: string
  headHash: string
  // What the user chose to rebase onto, as typed (a branch name or a hash).
  label: string
  base: RebaseCommit
  commits: RebaseCommit[]
  upstream: string | null
  // Tracked changes that autostash would put away, and files it leaves where they are.
  stashable: number
  untracked: number
  autoSquash: boolean
  // git.allowForcePush, which the built-in Git extension needs before it pushes a rewritten branch.
  forcePushAllowed: boolean
  autostash: boolean
  backup: boolean
  backupName: string
  // Why the editor cannot open for this base; the rest of the fields are then empty.
  error: string | null
}

// One line of the todo, in the order git replays them (oldest first).
export interface PlanStep {
  hash: string
  action: RebaseAction
  // The whole message when the user edited it, else null and git keeps the original.
  message: string | null
}

export interface StepCheck {
  hash: string
  // `unchecked` follows the first conflict: git would have stopped before it.
  state: 'ok' | 'conflict' | 'unchecked' | 'skipped'
  files: string[]
}

export interface RebaseCheck {
  // False when git is older than 2.40, which cannot try a replay without a checkout.
  supported: boolean
  steps: StepCheck[]
  error: string | null
}

export interface RebaseOptions {
  autostash: boolean
  backup: boolean
}

// How far a rebase that stopped has come, read from git's own state files.
export interface RebaseProgress {
  step: number
  total: number
  branch: string | null
  onto: string
  stoppedHash: string | null
  stoppedSubject: string
  // Why it waits: files to resolve, a commit to amend, or a command that failed.
  reason: 'conflict' | 'edit' | 'failed'
  // The uncommitted changes are put away and come back when the rebase ends.
  autostash: boolean
}

export const MAX_REBASE_COMMITS = 300
