import { replayOrder } from '../../core/rebase/groups.ts'
import { indexCommits, newPlan } from '../../core/rebase/plan.ts'
import { request } from '../rpc.ts'
import { scheduleCheck } from './check.ts'
import { patch, rb } from './store.ts'

// Reads the commits above `onto` and starts a plan for them.
export async function load(onto: string): Promise<void> {
  patch({ onto, source: null, plan: null, initial: null, check: null, checking: false, selected: null, details: new Map(), loadError: null })
  try {
    const source = await request('rebaseSource', { repo: rb.repo, onto })
    if (source.error) {
      patch({ source, loadError: source.error })
      return
    }
    const plan = newPlan(source.commits, source.autoSquash)
    patch({ source, index: indexCommits(source.commits), plan, initial: plan, autoSquash: source.autoSquash, fileView: source.fileView, selected: replayOrder(plan).at(-1) ?? null, options: { autostash: source.autostash, backup: source.backup }, now: Date.now() })
    scheduleCheck()
  } catch (error) {
    patch({ loadError: error instanceof Error ? error.message : String(error) })
  }
}
