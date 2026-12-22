import type { PlanStep, RebaseAction, RebaseOptions } from '../../core/model/rebase.ts'
import type { ActionResult } from '../../core/protocol/actions.ts'
import { melts } from '../../core/rebase/groups.ts'
import { buildTodo, shellQuote } from '../../core/rebase/todo.ts'
import { GitError } from '../git/git-runner.ts'
import { readOperation } from '../git/read-operation.ts'
import { freeBackupName } from '../git/read-rebase-source.ts'
import { readParsedStatus } from '../git/read-status.ts'
import { logOutput } from '../ui/output-log.ts'
import { currentBranch, failed, stoppedOnConflicts } from './context.ts'
import type { ActionContext } from './context.ts'
import { rebaseFolder, removeRebaseFiles, writeRebaseFiles } from './rebase-files.ts'

const FULL_HASH = /^[0-9a-f]{40}$/
const ACTIONS: readonly RebaseAction[] = ['pick', 'reword', 'edit', 'squash', 'fixup', 'drop']

export interface RebaseRun {
  // The commit to rebase onto, and how the user named it.
  onto: string
  label: string
  // The tip the plan was made for.
  head: string
  steps: PlanStep[]
  options: RebaseOptions
}

function badPlan(run: RebaseRun): string | null {
  if (!FULL_HASH.test(run.onto) || !FULL_HASH.test(run.head)) return 'The rebase base is not a commit.'
  if (run.steps.length === 0) return 'There is nothing to rebase.'
  const bad = run.steps.find((step) => !FULL_HASH.test(step.hash) || !ACTIONS.includes(step.action))
  return bad ? 'The plan holds a line git would not understand.' : null
}

const plural = (count: number): string => `${count} ${count === 1 ? 'commit' : 'commits'}`

// What to tell after a rebase that ended: the branch is rewritten, so the upstream may now be behind it in git's eyes.
async function afterwards(ctx: ActionContext, label: string, kept: number): Promise<string> {
  const git = ctx.repo.git
  const notes = [`Rebased ${plural(kept)} onto ${label}.`]
  const behind = Number((await git.probe(['rev-list', '--count', 'HEAD..@{u}']))?.trim())
  if (behind > 0) notes.push('Commits that were already on the upstream branch changed, so the branch needs a force push.')
  if ((await readParsedStatus(git)).conflicted.length > 0) notes.push('Your stashed changes conflict with the result. They are still in the stash.')
  return notes.join(' ')
}

// Runs `git rebase -i` with the plan as its todo, so hooks, conflicts and stops behave as in a terminal.
export async function runRebase(ctx: ActionContext, run: RebaseRun): Promise<ActionResult> {
  const git = ctx.repo.git
  const invalid = badPlan(run)
  if (invalid) return failed(invalid)
  const operation = await readOperation(git)
  if (operation) return failed(`A ${operation} is in progress. Finish or abort it first.`)
  const branch = await currentBranch(ctx)
  if (!branch) return failed('Check out a branch before rebasing it.')
  if ((await git.run(['rev-parse', 'HEAD'])).trim() !== run.head) return failed(`${branch} changed since the editor opened. Close it and open it again.`)

  const dir = await rebaseFolder(git)
  const todo = buildTodo(run.steps, { dir, git: git.binary })
  const todoPath = await writeRebaseFiles(git, todo.text, todo.files, dir)
  const backup = run.options.backup ? await freeBackupName(git, branch) : null
  if (backup) await git.run(['branch', backup, 'HEAD'])

  const kept = run.steps.filter((step) => step.action !== 'drop' && !melts(step.action)).length
  try {
    await git.run(['rebase', '-i', run.options.autostash ? '--autostash' : '--no-autostash', '--no-autosquash', run.onto], { timeoutMs: 0, env: { GIT_SEQUENCE_EDITOR: `cp ${shellQuote(todoPath)}` } })
  } catch (error) {
    if (!(error instanceof GitError) || (await readOperation(git)) !== 'rebase') {
      await removeRebaseFiles(git)
      throw error
    }
    if (error.isConflict) return { ...stoppedOnConflicts('Rebase'), stopped: true }
    logOutput(`rebase stopped in ${git.cwd}`, error.output)
    return { ok: false, message: `The rebase stopped: ${error.message} Fix it in the Changes tab, then continue or abort.`, output: true, stopped: true }
  }
  const stopped = (await readOperation(git)) === 'rebase'
  if (stopped) return { ok: true, message: 'The rebase stopped to let you edit a commit. Amend it, then continue from the Changes tab.', stopped: true }
  await removeRebaseFiles(git)
  const backupNote = backup ? ` The old branch is kept as ${backup}.` : ''
  return { ok: true, message: `${await afterwards(ctx, run.label, kept)}${backupNote}` }
}
