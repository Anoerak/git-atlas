import type { ActionResult, AtlasAction } from '../../core/protocol/actions.ts'
import { cleanOutput, gitMessage, stderrOf } from '../git/git-message.ts'
import { GitError } from '../git/git-runner.ts'
import { logOutput } from '../ui/output-log.ts'
import { checkout, createBranch, deleteBranch, renameBranch } from './branch-actions.ts'
import type { ActionContext } from './context.ts'
import { deleteBranches } from './health-actions.ts'
import { restore, undo } from './history-actions.ts'
import { copyCommitMessage, copyText, openCommitOnRemote, openFile, openMarkdown } from './editor-actions.ts'
import { cherryPick, merge, rebase, reset, revert } from './integrate-actions.ts'
import { moveBranch } from './move-actions.ts'
import { runRebase } from './rebase-actions.ts'
import { pickOnto } from './pick-actions.ts'
import { fetchAll, pull, push, pushTag } from './remote-actions.ts'
import { applyStash, createStash, dropStash, popStash } from './stash-actions.ts'
import { createTag, deleteTag } from './tag-actions.ts'
import { abortOperation, commit, continueOperation, discard, skipOperation, stage, unstage, unstageAll } from './worktree-actions.ts'

function dispatch(ctx: ActionContext, action: AtlasAction): Promise<ActionResult> {
  switch (action.kind) {
    case 'fetch': return fetchAll(ctx)
    case 'pull': return pull(ctx)
    case 'push': return push(ctx)
    case 'checkout': return checkout(ctx, action.ref, action.refKind)
    case 'createBranch': return createBranch(ctx, action.from)
    case 'renameBranch': return renameBranch(ctx, action.name)
    case 'deleteBranch': return deleteBranch(ctx, action.name, action.remote)
    case 'merge': return merge(ctx, action.ref, action.mode)
    case 'rebase': return rebase(ctx, action.onto)
    case 'rebaseRun': return runRebase(ctx, action)
    case 'cherryPick': return cherryPick(ctx, action.hash, action.merge)
    case 'pickOnto': return pickOnto(ctx, action.hash, action.target, action.record, action.checkout)
    case 'moveBranch': return moveBranch(ctx, action.branch, action.hash)
    case 'revert': return revert(ctx, action.hash, action.merge)
    case 'reset': return reset(ctx, action.hash, action.mode)
    case 'undo': return undo(ctx)
    case 'restore': return restore(ctx, action.hash)
    case 'deleteBranches': return deleteBranches(ctx, action.items, action.base)
    case 'createTag': return createTag(ctx, action.at)
    case 'deleteTag': return deleteTag(ctx, action.name)
    case 'pushTag': return pushTag(ctx, action.name)
    case 'stash': return createStash(ctx)
    case 'stashApply': return applyStash(ctx, action.ref)
    case 'stashPop': return popStash(ctx, action.ref)
    case 'stashDrop': return dropStash(ctx, action.ref)
    case 'stage': return stage(ctx, action.paths)
    case 'unstage': return unstage(ctx, action.paths)
    case 'discard': return discard(ctx, action.files)
    case 'unstageAll': return unstageAll(ctx)
    case 'commit': return commit(ctx, action.message, action.amend)
    case 'continueOperation': return continueOperation(ctx)
    case 'abortOperation': return abortOperation(ctx)
    case 'skipOperation': return skipOperation(ctx)
    case 'copy': return copyText(action.text)
    case 'copyMessage': return copyCommitMessage(ctx, action.hash)
    case 'openFile': return openFile(ctx, action.path)
    case 'openUrl': return openCommitOnRemote(ctx, action.hash)
    case 'openMarkdown': return openMarkdown(action.text)
  }
}

interface Failure {
  message: string
  // Everything git printed, as a terminal would show it.
  output: string
}

function failureOf(error: unknown): Failure {
  if (error instanceof GitError) return { message: error.message, output: error.output }
  // The built-in git extension throws "Failed to execute git" and keeps the reason in stderr.
  const stderr = stderrOf(error)
  const reason = gitMessage(stderr)
  if (reason) return { message: reason, output: cleanOutput(stderr) }
  return { message: error instanceof Error ? error.message : String(error), output: '' }
}

const lineCount = (text: string): number => text.split('\n').length

export async function runAction(ctx: ActionContext, action: AtlasAction): Promise<ActionResult> {
  try {
    return await dispatch(ctx, action)
  } catch (error) {
    const { message, output } = failureOf(error)
    const more = lineCount(output) > lineCount(message)
    if (more) logOutput(`${action.kind} failed in ${ctx.repo.git.cwd}`, output)
    return { ok: false, message, ...(more ? { output: true } : {}) }
  }
}
