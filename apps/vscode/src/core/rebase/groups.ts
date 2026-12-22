import type { PlanStep, RebaseAction } from '../model/rebase.ts'
import { messageOf } from './plan.ts'
import type { CommitIndex, Plan } from './plan.ts'

// A commit of the result with the commits melted into it.
export interface PlanGroup {
  head: string
  action: RebaseAction
  members: string[]
  // The message the user wrote for the result, or null when git keeps the original or combines them itself.
  message: string | null
}

export interface PlanSummary {
  total: number
  result: number
  squashed: number
  reworded: number
  dropped: number
  edits: number
}

const MELTS: readonly RebaseAction[] = ['squash', 'fixup']

export const melts = (action: RebaseAction | undefined): boolean => action !== undefined && MELTS.includes(action)

// The replayed rows, oldest first: the order git applies them in.
export const replayOrder = (plan: Plan): string[] => plan.order.filter((hash) => plan.actions[hash] !== undefined).reverse()

function effectiveMessage(plan: Plan, index: CommitIndex, head: string, members: number): string | null {
  const text = plan.messages[head]
  const commit = index.get(head)
  if (text === undefined || !commit) return null
  if (members > 0) return text
  return plan.actions[head] === 'reword' && text !== messageOf(commit) ? text : null
}

// Dropped rows are left out; a row that melts into a commit below it joins that commit's group.
export function groups(plan: Plan, index: CommitIndex): PlanGroup[] {
  const result: PlanGroup[] = []
  for (const hash of replayOrder(plan)) {
    const action = plan.actions[hash]!
    if (action === 'drop') continue
    const last = result.at(-1)
    if (melts(action) && last) last.members.push(hash)
    else result.push({ head: hash, action, members: [], message: null })
  }
  return result.map((group) => ({ ...group, message: effectiveMessage(plan, index, group.head, group.members.length) }))
}

// The group a row belongs to, whether it is the head or a member.
export function groupOf(plan: Plan, index: CommitIndex, hash: string): PlanGroup | null {
  return groups(plan, index).find((group) => group.head === hash || group.members.includes(hash)) ?? null
}

export function planSteps(plan: Plan, index: CommitIndex): PlanStep[] {
  const message = new Map(groups(plan, index).map((group) => [group.head, group.message]))
  return replayOrder(plan).map((hash) => ({ hash, action: plan.actions[hash]!, message: message.get(hash) ?? null }))
}

// The reason the plan cannot start, or null.
export function validate(plan: Plan, index: CommitIndex): string | null {
  const steps = planSteps(plan, index)
  if (steps.length === 0) return 'There is nothing to rebase.'
  const kept = steps.filter((step) => step.action !== 'drop')
  if (kept.length === 0) return 'Every commit is dropped, so nothing would be left on the branch.'
  const first = kept[0]!
  if (melts(first.action)) return `${index.get(first.hash)?.subject ?? first.hash} has no commit below it to melt into.`
  return null
}

export function summarize(plan: Plan, index: CommitIndex): PlanSummary {
  const all = groups(plan, index)
  const steps = planSteps(plan, index)
  return {
    total: steps.length,
    result: all.length,
    squashed: all.reduce((sum, group) => sum + group.members.length, 0),
    reworded: all.filter((group) => group.message !== null && group.members.length === 0).length,
    dropped: steps.filter((step) => step.action === 'drop').length,
    edits: steps.filter((step) => step.action === 'edit').length,
  }
}
