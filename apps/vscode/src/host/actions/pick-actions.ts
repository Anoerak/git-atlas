import { shortHash } from '../../core/model/commit.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { NO_MERGE_TREE, conflictHeading, pickMessage } from '../../core/tree/pick-text.ts'
import { GitError } from '../git/git-runner.ts'
import { parentOf, readPickPlan } from '../git/read-pick-plan.ts'
import { failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

// The author of the original commit, so the copy keeps its name and date; the committer is whoever does this.
async function authorEnv(ctx: ActionContext, hash: string): Promise<Record<string, string>> {
  const [name, email, date] = (await ctx.repo.git.run(['show', '-s', '--format=%an%x1f%ae%x1f%aI', hash, '--'])).trim().split('\x1f')
  return { GIT_AUTHOR_NAME: name ?? '', GIT_AUTHOR_EMAIL: email ?? '', GIT_AUTHOR_DATE: date ?? '' }
}

// Puts a commit on another branch without checking it out: the result is built as a tree on a copy, committed on top of the
// branch and the branch ref is moved to it. Nothing in the work tree or the index is touched.
export async function pickOnto(ctx: ActionContext, hash: string, target: string, record: boolean, checkout: boolean): Promise<ActionResult> {
  const git = ctx.repo.git
  const plan = await readPickPlan(git, hash, target)
  if (plan.alreadyHas) return failed(`${target} already has ${shortHash(hash)}.`)
  if (plan.empty && !plan.current) return failed(`${target} already has this change, so there is nothing to add.`)
  if (plan.current) {
    return guardConflicts('Cherry-pick', () => git.run(['cherry-pick', ...(record ? ['-x'] : []), ...(plan.merge ? ['-m', '1'] : []), hash], { timeoutMs: 0 }))
  }
  if (!plan.supported) return failed(NO_MERGE_TREE)
  if (plan.error) return failed(plan.error)
  if (plan.conflicts.length > 0) return failed(`${conflictHeading(plan.conflicts.length)}. Check out ${target} and cherry-pick there.`)
  const { parent } = await parentOf(git, hash)
  const tree = (await git.run(['merge-tree', '--write-tree', '--no-messages', `--merge-base=${parent}`, target, hash])).split('\n')[0]!.trim()
  const created = (
    await git.run(['commit-tree', tree, '-p', plan.targetTip, '-F', '-'], { stdin: `${pickMessage(plan.message, hash, record)}\n`, env: await authorEnv(ctx, hash) })
  ).trim()
  await git.run(['update-ref', '-m', `cherry-pick: ${plan.subject}`, `refs/heads/${target}`, created, plan.targetTip])
  const done = `Put ${shortHash(hash)} on ${target} as ${shortHash(created)}.`
  if (!checkout) return { ok: true, message: done }
  try {
    await git.run(['checkout', target, '--'])
    return { ok: true, message: done }
  } catch (error) {
    return { ok: true, message: `${done} It could not be checked out: ${error instanceof GitError ? error.message : String(error)}` }
  }
}

