import { lstat } from 'node:fs/promises'
import { join } from 'node:path'
import type { ActionResult, DiscardTarget } from '../../core/protocol/actions.ts'
import { confirm } from '../ui/prompts.ts'
import { readOperation } from '../git/read-operation.ts'
import { removeRebaseFiles } from './rebase-files.ts'
import { CANCELLED, DONE, failed, guardConflicts } from './context.ts'
import type { ActionContext } from './context.ts'

// The paths are file names from git's status, never patterns: without this, `*.rs` would also take `b.rs`.
const runOnPaths = (ctx: ActionContext, args: string[], paths: string[]) => ctx.repo.git.run(['--literal-pathspecs', ...args, '--', ...paths])

export async function stage(ctx: ActionContext, paths: string[]): Promise<ActionResult> {
  await runOnPaths(ctx, ['add'], paths)
  return DONE
}

export async function unstage(ctx: ActionContext, paths: string[]): Promise<ActionResult> {
  await runOnPaths(ctx, ['reset', '-q'], paths)
  return DONE
}

export async function unstageAll(ctx: ActionContext): Promise<ActionResult> {
  await ctx.repo.git.run(['reset', '-q'])
  return DONE
}

type Blocker = { path: string; kind: 'file' | 'folder' }

// What stands in the way of a file's name: a folder at it, or a file (a link is one) where one of its folders was.
async function inTheWay(root: string, path: string): Promise<Blocker | null> {
  const parts = path.split('/')
  for (let depth = 1; depth <= parts.length; depth++) {
    const at = parts.slice(0, depth).join('/')
    const found = await lstat(join(root, at)).catch(() => null)
    if (!found) return null
    if (found.isDirectory() !== (depth < parts.length)) return { path: at, kind: found.isDirectory() ? 'folder' : 'file' }
  }
  return null
}

// A submodule is a folder by nature: the index holds a commit at its name (mode 160000).
async function isSubmodule(ctx: ActionContext, path: string): Promise<boolean> {
  const entries = await runOnPaths(ctx, ['ls-files', '--stage', '-z'], [path])
  return entries.split('\0').some((entry) => entry.startsWith('160000 ') && entry.slice(entry.indexOf('\t') + 1) === path)
}

// The first of these names that something stands in the way of. git has no copy of what it would delete there.
async function firstBlocked(ctx: ActionContext, names: string[]): Promise<{ name: string; blocker: Blocker } | null> {
  for (const name of names) {
    const blocker = await inTheWay(ctx.repo.git.cwd, name)
    if (blocker && !(blocker.kind === 'folder' && (await isSubmodule(ctx, name)))) return { name, blocker }
  }
  return null
}

// Puts the tracked files back as the index has them and deletes the new ones: the untracked and those added with `git add -N`.
export async function discard(ctx: ActionContext, files: DiscardTarget[]): Promise<ActionResult> {
  const untracked = files.filter((file) => file.untracked).map((file) => file.path)
  const added = files.filter((file) => file.added).map((file) => file.path)
  const kept = files.filter((file) => !file.untracked && !file.added).map((file) => file.path)
  const restored = [...kept, ...files.flatMap((file) => (file.oldPath ? [file.oldPath] : []))]
  const subject = files.length === 1 ? files[0]!.path : `${files.length} files`
  const deleted = added.length > 0 ? 'New files are deleted. ' : untracked.length > 0 ? 'Untracked files are deleted. ' : ''
  if (!(await confirm(`Discard changes to ${subject}?`, 'Discard', `${deleted}This cannot be undone.`))) return CANCELLED
  // Every name is checked before anything is touched. `git checkout` deletes what stands in the way of a name it brings back.
  const back = await firstBlocked(ctx, restored)
  if (back) return failed(`Nothing was discarded: restoring ${back.name} would delete the ${back.blocker.kind} now at ${back.blocker.path}. Move it first.`)
  // `git clean` empties a folder now at a name, and `git rm` deletes through a folder that became a link.
  // An untracked name ending in `/` is a repository of its own, which clean leaves alone.
  const gone = await firstBlocked(ctx, [...added, ...untracked.filter((path) => !path.endsWith('/'))])
  if (gone) return failed(`Nothing was discarded: ${gone.blocker.path} is a ${gone.blocker.kind} now. Look at it again before discarding.`)
  // The old names come back first, so that a new file is never deleted when they cannot.
  if (restored.length > 0) await runOnPaths(ctx, ['checkout'], restored)
  // `git checkout` would empty a file added with `git add -N` and keep it listed, so git removes those.
  if (added.length > 0) await runOnPaths(ctx, ['rm', '-f', '-q'], added)
  if (untracked.length > 0) await runOnPaths(ctx, ['clean', '-f', '-q'], untracked)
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
