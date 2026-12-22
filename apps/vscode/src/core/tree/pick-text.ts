import { shortHash } from '../model/commit.ts'
import type { PickPlan } from '../model/pick.ts'

export const pickTitle = (plan: PickPlan): string => `Cherry-pick ${shortHash(plan.hash)} onto ${plan.target}`

export const conflictHeading = (count: number): string => `${count} ${count === 1 ? 'file would' : 'files would'} conflict`

export const SAFE_NOTE = 'Built on a copy: your working tree and the checked out branch are not touched.'
export const CURRENT_NOTE = 'The target is the checked-out branch, so git applies it in your working tree.'
export const NO_MERGE_TREE = 'This version of git cannot build the result without a checkout. Check the branch out and cherry-pick there.'

// What to do instead when the result would conflict: nothing is left half done on the target.
export const conflictExplain = (target: string): string =>
  `Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out ${target} and cherry-pick there.`

export function advanceText(plan: PickPlan, remote: string | null): string {
  const moves = `${plan.target} moves from ${shortHash(plan.targetTip)} to a new commit.`
  return remote ? `${moves} ${remote} stays where it is.` : moves
}

export const stayHint = (uncommitted: number): string => (uncommitted > 0 ? 'Nothing is checked out, so your uncommitted changes are not in the way.' : 'Nothing is checked out.')

export const checkoutHint = (uncommitted: number): string =>
  uncommitted > 0 ? `You will need to commit or stash your ${uncommitted} uncommitted ${uncommitted === 1 ? 'change' : 'changes'} first.` : 'The branch is checked out when it is done.'

export const confirmLabel = (plan: PickPlan): string => (plan.current ? 'Cherry-pick here' : `Cherry-pick onto ${plan.target}`)

// The message the new commit gets: the original one, and the line `git cherry-pick -x` adds.
export function pickMessage(message: string, hash: string, record: boolean): string {
  const body = message.trimEnd()
  return record ? `${body}\n\n(cherry picked from commit ${hash})` : body
}
