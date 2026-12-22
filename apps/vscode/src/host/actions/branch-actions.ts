import type { ActionResult, CheckoutKind } from '../../core/protocol/actions.ts'
import { GitError } from '../git/git-runner.ts'
import { askText, confirm } from '../ui/prompts.ts'
import { CANCELLED, DONE, failed, listRemotes } from './context.ts'
import type { ActionContext } from './context.ts'
import { deleteRemoteRef } from './remote-actions.ts'

async function branchNameError(ctx: ActionContext, name: string): Promise<string | null> {
  if (name.trim() === '') return 'Enter a name.'
  const valid = await ctx.repo.git.probe(['check-ref-format', '--branch', name])
  return valid === null ? `"${name}" is not a valid branch name.` : null
}

async function splitRemoteRef(ctx: ActionContext, ref: string): Promise<{ remote: string; branch: string } | null> {
  const remotes = (await listRemotes(ctx)).sort((a, b) => b.length - a.length)
  const remote = remotes.find((name) => ref.startsWith(`${name}/`))
  return remote ? { remote, branch: ref.slice(remote.length + 1) } : null
}

async function checkoutRemote(ctx: ActionContext, ref: string): Promise<ActionResult> {
  const parts = await splitRemoteRef(ctx, ref)
  if (!parts) return failed(`${ref} is not a remote branch.`)
  const exists = await ctx.repo.git.probe(['rev-parse', '--verify', '-q', `refs/heads/${parts.branch}`])
  await ctx.repo.git.run(exists ? ['checkout', parts.branch, '--'] : ['checkout', '--track', ref, '--'])
  return DONE
}

export async function checkout(ctx: ActionContext, ref: string, kind: CheckoutKind): Promise<ActionResult> {
  if (kind === 'remote') return checkoutRemote(ctx, ref)
  await ctx.repo.git.run(kind === 'branch' ? ['checkout', ref, '--'] : ['checkout', '--detach', ref, '--'])
  return DONE
}

export async function createBranch(ctx: ActionContext, from: string): Promise<ActionResult> {
  const name = await askText({ prompt: 'Name of the new branch (it will be checked out)', validate: (value) => branchNameError(ctx, value) })
  if (!name) return CANCELLED
  await ctx.repo.git.run(['checkout', '-b', name.trim(), from, '--'])
  return DONE
}

export async function renameBranch(ctx: ActionContext, current: string): Promise<ActionResult> {
  const name = await askText({ prompt: `Rename ${current} to`, value: current, validate: (value) => branchNameError(ctx, value) })
  if (!name || name.trim() === current) return CANCELLED
  await ctx.repo.git.run(['branch', '-m', current, name.trim()])
  return DONE
}

async function deleteLocal(ctx: ActionContext, name: string): Promise<ActionResult> {
  if (!(await confirm(`Delete branch ${name}?`, 'Delete'))) return CANCELLED
  try {
    await ctx.repo.git.run(['branch', '-d', name])
  } catch (error) {
    if (!(error instanceof GitError) || !/not fully merged/i.test(error.stderr)) throw error
    if (!(await confirm(`${name} has commits that are not merged anywhere else.`, 'Delete anyway', 'The commits stay in the reflog for a while, but no branch will point to them.'))) return CANCELLED
    await ctx.repo.git.run(['branch', '-D', name])
  }
  return DONE
}

async function deleteRemote(ctx: ActionContext, remote: string, name: string): Promise<ActionResult> {
  const branch = name.startsWith(`${remote}/`) ? name.slice(remote.length + 1) : name
  if (!(await confirm(`Delete ${branch} from ${remote}?`, 'Delete', 'This removes the branch on the remote for everyone.'))) return CANCELLED
  await deleteRemoteRef(ctx, remote, `refs/heads/${branch}`)
  return DONE
}

export function deleteBranch(ctx: ActionContext, name: string, remote: string | null): Promise<ActionResult> {
  return remote ? deleteRemote(ctx, remote, name) : deleteLocal(ctx, name)
}
