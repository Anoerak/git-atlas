import { melts } from '../../core/rebase/groups.ts'
import type { PlanStep, RebaseCheck, StepCheck } from '../../core/model/rebase.ts'
import type { GitRunner } from './git-runner.ts'
import { parentOf, tryPick } from './read-pick-plan.ts'

// The commits made while checking are never reachable from a ref, so git collects them later.
const CHECK_IDENTITY = { GIT_AUTHOR_NAME: 'Git Atlas', GIT_AUTHOR_EMAIL: 'atlas@localhost', GIT_COMMITTER_NAME: 'Git Atlas', GIT_COMMITTER_EMAIL: 'atlas@localhost' }

const commitTree = async (git: GitRunner, tree: string, parent: string): Promise<string> => (await git.run(['commit-tree', tree, '-p', parent, '-m', 'git-atlas rebase check'], { env: CHECK_IDENTITY })).trim()

// Replays the plan on a copy the way git would, one commit at a time with `merge-tree`, and says where it would stop.
// Nothing in the work tree, the index or any ref is touched.
export async function checkRebase(git: GitRunner, onto: string, steps: readonly PlanStep[]): Promise<RebaseCheck> {
  const done: StepCheck[] = []
  let tip = onto
  // The parent of the commit built last, which a squash keeps.
  let tipParent: string | null = null
  let stopped = false
  let error: string | null = null

  for (const step of steps) {
    if (step.action === 'drop') {
      done.push({ hash: step.hash, state: 'skipped', files: [] })
      continue
    }
    if (stopped) {
      done.push({ hash: step.hash, state: 'unchecked', files: [] })
      continue
    }
    const { parent } = await parentOf(git, step.hash)
    const trial = await tryPick(git, parent, tip, step.hash)
    if (!trial.supported) return { supported: false, steps: [], error: null }
    if (trial.error || trial.conflicts.length > 0 || !trial.tree) {
      stopped = true
      error = trial.error
      done.push({ hash: step.hash, state: trial.error ? 'unchecked' : 'conflict', files: trial.conflicts })
      continue
    }
    done.push({ hash: step.hash, state: 'ok', files: [] })
    const melting = melts(step.action) && tipParent !== null
    const base: string = melting ? tipParent! : tip
    if (!melting) tipParent = tip
    tip = await commitTree(git, trial.tree, base)
  }
  return { supported: true, steps: done, error }
}
