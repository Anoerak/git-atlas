import * as vscode from 'vscode'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { stderrOf } from '../git/git-message.ts'
import { confirm, pickOne } from '../ui/prompts.ts'
import { CANCELLED, DONE, chooseRemote, currentBranch, failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

// Network commands go through the built-in git API so VS Code's credential prompts apply.
export async function fetchAll(ctx: ActionContext): Promise<ActionResult> {
  await ctx.repo.api.fetch({ all: true })
  return DONE
}

const upstreamOf = (ctx: ActionContext): Promise<string | null> => ctx.repo.git.probe(['rev-parse', '--abbrev-ref', '--symbolic-full-name', '@{u}'])

// A plain `git pull` refuses to guess when both sides have new commits and `pull.rebase` is not set.
const DIVERGED = /divergent branches|reconcile/i
// "! [rejected]" is git turning the push down; "! [remote rejected]" is the server, and says why itself.
const REJECTED = /^\s*!\s+\[rejected\]/m

const COMBINE = [
  { label: 'Merge', description: 'git merge: keeps both histories and adds a merge commit', value: ['merge', '--no-edit', '@{u}', '--'] },
  { label: 'Rebase', description: 'git rebase: replays your commits on top, rewriting them', value: ['rebase', '@{u}', '--'] },
]

// The fetch of the failed pull already brought the remote commits in, so combining them is local.
async function combine(ctx: ActionContext, branch: string): Promise<ActionResult> {
  const args = await pickOne(COMBINE, `${branch} and its upstream branch both have new commits. How should they be combined?`)
  if (!args) return CANCELLED
  return guardConflicts('Pull', () => ctx.repo.git.run(args, { timeoutMs: 0 }))
}

export async function pull(ctx: ActionContext): Promise<ActionResult> {
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before pulling.')
  if (!(await upstreamOf(ctx))) return failed(`${branch} has no upstream branch, so there is nothing to pull. Push it first to publish it.`)
  try {
    await ctx.repo.api.pull()
    return DONE
  } catch (error) {
    if (DIVERGED.test(stderrOf(error))) return combine(ctx, branch)
    throw error
  }
}

// ForcePushMode.ForceWithLease of the built-in Git extension, whose API takes the number.
const FORCE_WITH_LEASE = 1

// The upstream's tip is a commit this branch used to point at, and is not in it any more: the history was rewritten here by a
// rebase or a reset, so only a force push can publish it. A branch that merely fell behind still has that tip below it.
async function rewrittenSincePush(ctx: ActionContext, branch: string): Promise<boolean> {
  const git = ctx.repo.git
  const tip = (await git.probe(['rev-parse', '--verify', '--quiet', '@{u}']))?.trim()
  if (!tip) return false
  if ((await git.probe(['merge-base', '--is-ancestor', tip, 'HEAD'])) !== null) return false
  const seen = await git.probe(['rev-list', '--walk-reflogs', `refs/heads/${branch}`])
  return seen?.split('\n').includes(tip) ?? false
}

async function forcePush(ctx: ActionContext, branch: string): Promise<ActionResult> {
  if (!vscode.workspace.getConfiguration('git').get<boolean>('allowForcePush', false)) {
    return failed(`${branch} was rewritten here, so pushing it needs a force push, which is off in VS Code. Turn on "Allow force push" in the Git Atlas options (Pull and fetch), then push again.`)
  }
  const detail = 'The branch was rewritten here (by a rebase or a reset), so the remote copy has to be replaced. Git Atlas pushes with --force-with-lease: it refuses if somebody else pushed since your last fetch.'
  if (!(await confirm(`Force push ${branch}?`, 'Force push', detail))) return CANCELLED
  const git = ctx.repo.git
  const remote = (await git.probe(['config', '--get', `branch.${branch}.remote`]))?.trim()
  const merge = (await git.probe(['config', '--get', `branch.${branch}.merge`]))?.trim()
  if (!remote || !merge) return failed(`${branch} has no upstream branch to force push to.`)
  await ctx.repo.api.push(remote, `${branch}:${merge}`, false, FORCE_WITH_LEASE)
  return { ok: true, message: `Force pushed ${branch}.` }
}

export async function push(ctx: ActionContext): Promise<ActionResult> {
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before pushing.')
  if (await upstreamOf(ctx)) {
    try {
      await ctx.repo.api.push()
    } catch (error) {
      if (REJECTED.test(stderrOf(error))) {
        if (await rewrittenSincePush(ctx, branch)) return forcePush(ctx, branch)
        return failed('The remote has commits you do not have. Pull first, then push again.')
      }
      throw error
    }
    return DONE
  }
  const remote = await chooseRemote(ctx, `Publish ${branch} to which remote?`)
  if (remote === null) return failed('This repository has no remote.')
  if (!remote) return CANCELLED
  await ctx.repo.api.push(remote, branch, true)
  return DONE
}

// The built-in API hands the second argument to `git push <remote> <ref>` unchanged, so a refspec works.
export async function deleteRemoteRef(ctx: ActionContext, remote: string, ref: string): Promise<void> {
  await ctx.repo.api.push(remote, `:${ref}`)
}

export async function pushTag(ctx: ActionContext, name: string): Promise<ActionResult> {
  const remote = await chooseRemote(ctx, `Push tag ${name} to which remote?`)
  if (remote === null) return failed('This repository has no remote.')
  if (!remote) return CANCELLED
  await ctx.repo.api.push(remote, `refs/tags/${name}`)
  return DONE
}
