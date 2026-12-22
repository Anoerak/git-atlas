import { baseNameOf } from '../../core/health/base.ts'
import { deletePrompt } from '../../core/health/confirm.ts'
import { protectedReason } from '../../core/health/protect.ts'
import type { DeleteItem } from '../../core/model/health.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { shortHash } from '../../core/model/commit.ts'
import { GitError } from '../git/git-runner.ts'
import { confirm } from '../ui/prompts.ts'
import { CANCELLED, currentBranch, failed, listRemotes } from './context.ts'
import type { ActionContext } from './context.ts'
import { deleteRemoteRef } from './remote-actions.ts'

const MAX_REPORTED = 3

const reasonOf = (error: unknown): string => (error instanceof Error ? error.message : String(error)).split('\n')[0] ?? ''

// The reason a branch is left alone, or null when it can go.
function refusal(item: DeleteItem, current: string | null, baseName: string | null, remoteNames: string[]): string | null {
  const branch = item.remote ? item.name.slice(item.remote.length + 1) : item.name
  const reason = protectedReason({ name: branch, current: !item.remote && branch === current, otherWorktree: false, baseName })
  return reason ? `${reason.toLowerCase()}` : remoteNames.length > 0 && item.remote && !remoteNames.includes(item.remote) ? 'that remote no longer exists' : null
}

// The branch must still be where the dialog saw it, so commits made since are never deleted unseen.
async function unchanged(ctx: ActionContext, item: DeleteItem): Promise<string | null> {
  const ref = item.remote ? `refs/remotes/${item.name}` : `refs/heads/${item.name}`
  const at = (await ctx.repo.git.probe(['rev-parse', '--verify', '-q', ref]))?.trim()
  if (!at) return 'it does not exist any more'
  return at === item.hash ? null : 'it has new commits since the list was read'
}

async function deleteOne(ctx: ActionContext, item: DeleteItem): Promise<void> {
  if (item.remote) await deleteRemoteRef(ctx, item.remote, `refs/heads/${item.name.slice(item.remote.length + 1)}`)
  else await ctx.repo.git.run(['branch', '-D', '--', item.name])
}

export async function deleteBranches(ctx: ActionContext, items: DeleteItem[], base: string | null): Promise<ActionResult> {
  if (items.length === 0) return failed('No branches are selected.')
  const [current, remoteNames] = await Promise.all([currentBranch(ctx), listRemotes(ctx)])
  const baseName = baseNameOf(base, remoteNames)
  const blocked = items.flatMap((item) => {
    const reason = refusal(item, current, baseName, remoteNames)
    return reason ? [`${item.name}: ${reason}`] : []
  })
  if (blocked.length > 0) return failed(`Nothing was deleted. ${blocked.slice(0, MAX_REPORTED).join('; ')}.`)

  const prompt = deletePrompt(items, base)
  if (!(await confirm(prompt.message, prompt.label, prompt.detail))) return CANCELLED

  const deleted: DeleteItem[] = []
  const skipped: string[] = []
  // Local branches are independent. A remote that fails once will fail again, so the first remote failure ends the run.
  for (const item of [...items.filter((entry) => !entry.remote), ...items.filter((entry) => entry.remote)]) {
    const changed = await unchanged(ctx, item)
    if (changed) {
      skipped.push(`${item.name}: ${changed}`)
      continue
    }
    try {
      await deleteOne(ctx, item)
      deleted.push(item)
    } catch (error) {
      skipped.push(`${item.name}: ${error instanceof GitError ? error.message : reasonOf(error)}`)
      if (item.remote) break
    }
  }
  const lost = deleted.filter((item) => item.unmerged && !item.remote).slice(0, MAX_REPORTED)
  const recover = lost.length > 0 ? ` To bring one back: ${lost.map((item) => `${item.name} was at ${shortHash(item.hash)}`).join(', ')}.` : ''
  if (skipped.length === 0) return { ok: true, message: `Deleted ${deleted.length === 1 ? '1 branch' : `${deleted.length} branches`}.${recover}` }
  const head = `Deleted ${deleted.length} of ${items.length}. ${skipped.slice(0, MAX_REPORTED).join('; ')}${skipped.length > MAX_REPORTED ? ` and ${skipped.length - MAX_REPORTED} more` : ''}.`
  return { ok: false, message: `${head}${recover}` }
}
