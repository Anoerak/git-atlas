import type { ActionResult } from '../../core/protocol/actions.ts'
import type { ManagedRepo } from '../repos/repo-registry.ts'
import { GitError } from '../git/git-runner.ts'
import { pickOne } from '../ui/prompts.ts'

export interface ActionContext {
  repo: ManagedRepo
}

export const DONE: ActionResult = { ok: true, message: null }
// The user dismissed a prompt: nothing changed and nothing needs saying.
export const CANCELLED: ActionResult = DONE

export function failed(message: string): ActionResult {
  return { ok: false, message }
}

export function stoppedOnConflicts(label: string): ActionResult {
  return failed(`${label} stopped on conflicts. Resolve them in the Changes tab, then continue or abort.`)
}

// Runs a step that can stop on conflicts and reports them instead of throwing.
export async function guardConflicts(label: string, step: () => Promise<unknown>): Promise<ActionResult> {
  try {
    await step()
    return DONE
  } catch (error) {
    if (error instanceof GitError && error.isConflict) return stoppedOnConflicts(label)
    throw error
  }
}

export async function listRemotes(ctx: ActionContext): Promise<string[]> {
  const text = await ctx.repo.git.run(['remote'])
  return text.split('\n').map((name) => name.trim()).filter(Boolean)
}

export async function chooseRemote(ctx: ActionContext, placeHolder: string): Promise<string | null | undefined> {
  const remotes = await listRemotes(ctx)
  if (remotes.length === 0) return null
  if (remotes.length === 1) return remotes[0]
  return pickOne(remotes.map((remote) => ({ label: remote, value: remote })), placeHolder)
}

export async function currentBranch(ctx: ActionContext): Promise<string | null> {
  return (await ctx.repo.git.probe(['symbolic-ref', '--short', '-q', 'HEAD']))?.trim() || null
}
