import { shortHash } from '../../core/model/commit.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { isBlocked } from '../../core/tree/move-text.ts'
import { readMovePlan } from '../git/read-move-plan.ts'
import { failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

// Moves a local branch to a commit. The dialog has shown what changes and asked; this only refuses what cannot be done safely.
export async function moveBranch(ctx: ActionContext, branch: string, hash: string): Promise<ActionResult> {
  const git = ctx.repo.git
  const plan = await readMovePlan(git, branch, hash)
  if (plan.kind === 'same') return failed(`${branch} is already at ${shortHash(plan.to)}.`)
  if (isBlocked(plan)) return failed(`${branch} is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.`)
  if (plan.current) return guardConflicts('Move', () => git.run(['merge', '--ff-only', plan.to, '--'], { timeoutMs: 0 }))
  await git.run(['update-ref', '-m', `Git Atlas: move ${branch} to ${shortHash(plan.to)}`, `refs/heads/${branch}`, plan.to, plan.from])
  return { ok: true, message: `Moved ${branch} to ${shortHash(plan.to)}.` }
}

