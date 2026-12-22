import type { RebaseAction } from '../../core/model/rebase.ts'
import { replayOrder } from '../../core/rebase/groups.ts'
import { isEdited, moveRow, newPlan, setAction, setMessage } from '../../core/rebase/plan.ts'
import type { Plan } from '../../core/rebase/plan.ts'
import { scheduleCheck } from './check.ts'
import { patch, rb } from './store.ts'

export const isPlanEdited = (): boolean => rb.plan !== null && rb.initial !== null && isEdited(rb.plan, rb.initial)

function apply(plan: Plan): void {
  if (plan === rb.plan) return
  patch({ plan })
  scheduleCheck()
}

export function changeAction(hash: string, action: RebaseAction): void {
  if (rb.plan) apply(setAction(rb.plan, hash, action))
}

export function moveTo(hash: string, before: string | null): void {
  if (rb.plan) apply(moveRow(rb.plan, hash, before))
}

export function editMessage(head: string, message: string | null): void {
  if (rb.plan) apply(setMessage(rb.plan, head, message))
}

// Back to how the editor opened, or to the autosquashed order when the switch is on.
export function resetPlan(): void {
  if (!rb.source) return
  const plan = newPlan(rb.source.commits, rb.autoSquash)
  patch({ plan, initial: plan, selected: replayOrder(plan).at(-1) ?? null })
  scheduleCheck()
}

export function setAutoSquash(on: boolean): void {
  patch({ autoSquash: on })
  resetPlan()
}
