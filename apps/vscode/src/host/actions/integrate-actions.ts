import { shortHash } from '../../core/model/commit.ts'
import type { ActionResult, ResetMode } from '../../core/protocol/actions.ts'
import { confirm, pickOne } from '../ui/prompts.ts'
import { CANCELLED, DONE, currentBranch, failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

const label = (ref: string): string => (/^[0-9a-f]{40}$/.test(ref) ? shortHash(ref) : ref)

const MERGE_FLAGS = { ff: [] as string[], 'no-ff': ['--no-ff'] }

async function askMergeFlags(ref: string, branch: string): Promise<string[] | undefined> {
  return pickOne(
    [
      { label: 'Fast-forward when possible', description: 'git merge', value: MERGE_FLAGS.ff },
      { label: 'Always create a merge commit', description: 'git merge --no-ff', value: MERGE_FLAGS['no-ff'] },
    ],
    `Merge ${label(ref)} into ${branch}`,
  )
}

export async function merge(ctx: ActionContext, ref: string, mode?: 'ff' | 'no-ff'): Promise<ActionResult> {
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before merging.')
  const flags = mode ? MERGE_FLAGS[mode] : await askMergeFlags(ref, branch)
  if (!flags) return CANCELLED
  return guardConflicts('Merge', () => ctx.repo.git.run(['merge', '--no-edit', ...flags, ref, '--'], { timeoutMs: 0 }))
}

export async function rebase(ctx: ActionContext, onto: string): Promise<ActionResult> {
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before rebasing.')
  const detail = 'Rebasing rewrites the commits of this branch. If it was already pushed you will need to force-push it.'
  if (!(await confirm(`Rebase ${branch} onto ${label(onto)}?`, 'Rebase', detail))) return CANCELLED
  return guardConflicts('Rebase', () => ctx.repo.git.run(['rebase', onto, '--'], { timeoutMs: 0 }))
}

export async function cherryPick(ctx: ActionContext, hash: string, isMerge: boolean): Promise<ActionResult> {
  const detail = isMerge ? 'This is a merge commit, so the changes are taken relative to its first parent.' : undefined
  if (!(await confirm(`Cherry-pick ${shortHash(hash)} onto the current branch?`, 'Cherry-pick', detail))) return CANCELLED
  return guardConflicts('Cherry-pick', () => ctx.repo.git.run(['cherry-pick', ...(isMerge ? ['-m', '1'] : []), hash], { timeoutMs: 0 }))
}

export async function revert(ctx: ActionContext, hash: string, isMerge: boolean): Promise<ActionResult> {
  const detail = isMerge ? 'This is a merge commit, so it is reverted relative to its first parent.' : undefined
  if (!(await confirm(`Revert ${shortHash(hash)}?`, 'Revert', detail ?? 'A new commit that undoes it is created.'))) return CANCELLED
  return guardConflicts('Revert', () => ctx.repo.git.run(['revert', '--no-edit', ...(isMerge ? ['-m', '1'] : []), hash], { timeoutMs: 0 }))
}

export async function reset(ctx: ActionContext, hash: string, mode: ResetMode): Promise<ActionResult> {
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before resetting.')
  if (mode === 'hard') {
    const detail = 'Uncommitted changes in tracked files are lost. Commits that are no longer on the branch stay in the reflog for a while.'
    if (!(await confirm(`Hard reset ${branch} to ${shortHash(hash)}?`, 'Hard reset', detail))) return CANCELLED
  }
  await ctx.repo.git.run(['reset', `--${mode}`, hash, '--'])
  return DONE
}
