import { shortHash } from '../../core/model/commit.ts'
import type { UndoPlan } from '../../core/model/reflog.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { GitError } from '../git/git-runner.ts'
import { readOperation } from '../git/read-operation.ts'
import { readReflog } from '../git/read-reflog.ts'
import { confirm } from '../ui/prompts.ts'
import { CANCELLED, DONE, currentBranch, failed } from './context.ts'
import type { ActionContext } from './context.ts'

const LOCAL_CHANGES = /not uptodate|would be overwritten|Cannot merge/i

async function guardOperation(ctx: ActionContext): Promise<ActionResult | null> {
  const operation = await readOperation(ctx.repo.git)
  return operation ? failed(`A ${operation} is in progress. Finish or abort it first.`) : null
}

// git refuses a reset --keep or a checkout that would overwrite local changes; say what to do about it.
async function explainLocalChanges(step: () => Promise<ActionResult>): Promise<ActionResult> {
  try {
    return await step()
  } catch (error) {
    if (error instanceof GitError && LOCAL_CHANGES.test(error.stderr)) return failed(`${error.message} Commit or stash your local changes, then try again.`)
    throw error
  }
}

async function applyPlan(ctx: ActionContext, plan: UndoPlan): Promise<ActionResult> {
  const git = ctx.repo.git
  if (plan.mode !== 'checkout') {
    await git.run(['reset', `--${plan.mode}`, plan.hash, '--'])
    return DONE
  }
  const branch = plan.ref
  if (branch && (await git.probe(['rev-parse', '--verify', '-q', `refs/heads/${branch}`]))) {
    await git.run(['checkout', branch, '--'])
    return DONE
  }
  await git.run(['checkout', '--detach', plan.hash, '--'])
  return { ok: true, message: branch ? `${branch} no longer exists, so HEAD is detached at ${shortHash(plan.hash)}.` : null }
}

// Undoes the newest move of HEAD after saying what it does; the reflog is the only record it relies on.
export async function undo(ctx: ActionContext): Promise<ActionResult> {
  const blocked = await guardOperation(ctx)
  if (blocked) return blocked
  const { undo: plan, undoReason } = await readReflog(ctx.repo.git)
  if (!plan) return failed(undoReason ?? 'There is nothing to undo.')
  if (!(await confirm(`${plan.title}?`, 'Undo', plan.detail))) return CANCELLED
  return explainLocalChanges(() => applyPlan(ctx, plan))
}

function restoreDetail(branch: string, hash: string, leaving: number): string {
  const moves = leaving === 0 ? `${branch} moves forward to ${shortHash(hash)}.` : `${leaving} ${leaving === 1 ? 'commit leaves' : 'commits leave'} ${branch} and stay in the reflog for a while.`
  return `${moves} Files are put back too. Uncommitted changes are kept, and if they would be overwritten git stops and nothing changes.`
}

// Puts the checked-out branch back to a commit the reflog remembers.
export async function restore(ctx: ActionContext, hash: string): Promise<ActionResult> {
  const blocked = await guardOperation(ctx)
  if (blocked) return blocked
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before restoring it.')
  const leaving = Number((await ctx.repo.git.probe(['rev-list', '--count', `${hash}..HEAD`, '--']))?.trim()) || 0
  if (!(await confirm(`Put ${branch} back to ${shortHash(hash)}?`, 'Restore', restoreDetail(branch, hash, leaving)))) return CANCELLED
  return explainLocalChanges(async () => {
    await ctx.repo.git.run(['reset', '--keep', hash, '--'])
    return DONE
  })
}
