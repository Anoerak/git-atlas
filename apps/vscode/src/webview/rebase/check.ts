import { planSteps } from '../../core/rebase/groups.ts'
import { request } from '../rpc.ts'
import { patch, rb } from './store.ts'

const DELAY_MS = 250
let timer: number | undefined
let latest = 0

// Asks the host where the plan would stop. Edits come quickly, so only the last one is checked and older answers are dropped.
export function scheduleCheck(): void {
  window.clearTimeout(timer)
  const mine = ++latest
  patch({ checking: true })
  timer = window.setTimeout(async () => {
    const { source, plan, index, repo } = rb
    if (!source || !plan) return
    try {
      const check = await request('rebaseCheck', { repo, onto: source.base.hash, steps: planSteps(plan, index) })
      if (mine === latest) patch({ check, checking: false })
    } catch (error) {
      if (mine === latest) patch({ check: { supported: true, steps: [], error: error instanceof Error ? error.message : String(error) }, checking: false })
    }
  }, DELAY_MS)
}
