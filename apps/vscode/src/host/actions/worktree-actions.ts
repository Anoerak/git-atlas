import type { ActionResult, DiscardTarget } from '../../core/protocol/actions.ts'
import { confirm } from '../ui/prompts.ts'
import { readOperation } from '../git/read-operation.ts'
import { removeRebaseFiles } from './rebase-files.ts'
import { CANCELLED, DONE, failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

export async function stage(ctx: ActionContext, paths: string[]): Promise<ActionResult> {
  await ctx.repo.git.run(['add', '--', ...paths])
  return DONE
}

export async function unstage(ctx: ActionContext, paths: string[]): Promise<ActionResult> {
  await ctx.repo.git.run(['reset', '-q', '--', ...paths])
  return DONE
}

export async function unstageAll(ctx: ActionContext): Promise<ActionResult> {
  await ctx.repo.git.run(['reset', '-q'])
  return DONE
}

export async function discard(ctx: ActionContext, files: DiscardTarget[]): Promise<ActionResult> {
  const untracked = files.filter((file) => file.untracked).map((file) => file.path)
  const tracked = files.filter((file) => !file.untracked).map((file) => file.path)
  const subject = files.length === 1 ? files[0]!.path : `${files.length} files`
  const detail = untracked.length > 0 ? 'Untracked files are deleted. This cannot be undone.' : 'This cannot be undone.'
  if (!(await confirm(`Discard changes to ${subject}?`, 'Discard', detail))) return CANCELLED
  if (tracked.length > 0) await ctx.repo.git.run(['checkout', '--', ...tracked])
  if (untracked.length > 0) await ctx.repo.git.run(['clean', '-f', '-q', '--', ...untracked])
  return DONE
}

export async function commit(ctx: ActionContext, message: string, amend: boolean): Promise<ActionResult> {
  const text = message.trim()
  if (text === '' && !amend) return failed('Enter a commit message.')
  const hasStaged = (await ctx.repo.git.probe(['diff', '--cached', '--quiet'])) === null
  if (!hasStaged && !amend) return failed('Nothing is staged. Stage some changes first.')
  const args = ['commit', ...(amend ? ['--amend'] : []), ...(text === '' ? ['--no-edit'] : ['-F', '-'])]
  await ctx.repo.git.run(args, { stdin: text, timeoutMs: 0 })
  return DONE
}

const CONTINUE: Record<string, string[]> = {
  merge: ['commit', '--no-edit'],
  rebase: ['rebase', '--continue'],
  'cherry-pick': ['cherry-pick', '--continue'],
  revert: ['revert', '--continue'],
}

export async function continueOperation(ctx: ActionContext): Promise<ActionResult> {
  const operation = await readOperation(ctx.repo.git)
  if (!operation) return failed('No merge, rebase, cherry-pick or revert is in progress.')
  const result = await guardConflicts(operation, () => ctx.repo.git.run(CONTINUE[operation]!, { timeoutMs: 0 }))
  await clearRebaseFilesWhenDone(ctx)
  return result
}

const SKIP: Record<string, string[]> = { rebase: ['rebase', '--skip'], 'cherry-pick': ['cherry-pick', '--skip'], revert: ['revert', '--skip'] }

// Leaves out the commit the operation stopped on and goes on with the next one.
export async function skipOperation(ctx: ActionContext): Promise<ActionResult> {
  const operation = await readOperation(ctx.repo.git)
  if (!operation) return failed('No merge, rebase, cherry-pick or revert is in progress.')
  const args = SKIP[operation]
  if (!args) return failed('A merge has no commit to skip. Abort it instead.')
  const result = await guardConflicts(operation, () => ctx.repo.git.run(args, { timeoutMs: 0 }))
  await clearRebaseFilesWhenDone(ctx)
  return result
}

// The todo and messages of an interactive rebase are kept while it can still be continued.
async function clearRebaseFilesWhenDone(ctx: ActionContext): Promise<void> {
  if ((await readOperation(ctx.repo.git)) === null) await removeRebaseFiles(ctx.repo.git)
}

export async function abortOperation(ctx: ActionContext): Promise<ActionResult> {
  const operation = await readOperation(ctx.repo.git)
  if (!operation) return failed('No merge, rebase, cherry-pick or revert is in progress.')
  if (!(await confirm(`Abort the ${operation}?`, 'Abort', 'Everything done so far by this operation is undone.'))) return CANCELLED
  await ctx.repo.git.run([operation, '--abort'])
  await clearRebaseFilesWhenDone(ctx)
  return DONE
}
