import type { ActionResult } from '../../core/protocol/actions.ts'
import { askText, confirm } from '../ui/prompts.ts'
import { CANCELLED, DONE, failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

export async function createStash(ctx: ActionContext): Promise<ActionResult> {
  const message = await askText({ prompt: 'Stash message (optional)', placeHolder: 'Untracked files are stashed too' })
  if (message === undefined) return CANCELLED
  const output = await ctx.repo.git.run(['stash', 'push', '--include-untracked', ...(message.trim() ? ['-m', message.trim()] : [])])
  return /No local changes/i.test(output) ? failed('There are no changes to stash.') : DONE
}

export function applyStash(ctx: ActionContext, ref: string): Promise<ActionResult> {
  return guardConflicts('Applying the stash', () => ctx.repo.git.run(['stash', 'apply', ref]))
}

export function popStash(ctx: ActionContext, ref: string): Promise<ActionResult> {
  return guardConflicts('Applying the stash', () => ctx.repo.git.run(['stash', 'pop', ref]))
}

export async function dropStash(ctx: ActionContext, ref: string): Promise<ActionResult> {
  if (!(await confirm(`Drop ${ref}?`, 'Drop', 'The stashed changes are deleted.'))) return CANCELLED
  await ctx.repo.git.run(['stash', 'drop', ref])
  return DONE
}
