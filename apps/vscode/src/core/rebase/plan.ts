import type { RebaseAction, RebaseCommit } from '../model/rebase.ts'
import { autosquashOrder } from './autosquash.ts'

// The rebase as the editor holds it. `order` is what is on screen, newest first, and includes the rows git does not replay.
export interface Plan {
  order: string[]
  // Every replayed commit has an action.
  actions: Record<string, RebaseAction>
  // Messages the user wrote, by the commit that holds them: the one that is reworded, or the first of a squash.
  messages: Record<string, string>
}

export type CommitIndex = ReadonlyMap<string, RebaseCommit>

export const indexCommits = (commits: readonly RebaseCommit[]): CommitIndex => new Map(commits.map((commit) => [commit.hash, commit]))

export const isReplayed = (commit: RebaseCommit | undefined): commit is RebaseCommit => commit?.kind === 'pick'

export const messageOf = (commit: RebaseCommit): string => (commit.body === '' ? commit.subject : `${commit.subject}\n\n${commit.body}`)

export function newPlan(commits: readonly RebaseCommit[], autoSquash: boolean): Plan {
  const actions: Record<string, RebaseAction> = {}
  for (const commit of commits) if (isReplayed(commit)) actions[commit.hash] = 'pick'
  const plan: Plan = { order: commits.map((commit) => commit.hash), actions, messages: {} }
  return autoSquash ? autosquashOrder(plan, indexCommits(commits)) : plan
}

export function setAction(plan: Plan, hash: string, action: RebaseAction): Plan {
  if (plan.actions[hash] === undefined || plan.actions[hash] === action) return plan
  return { ...plan, actions: { ...plan.actions, [hash]: action } }
}

// A null or empty message takes the edit back.
export function setMessage(plan: Plan, hash: string, message: string | null): Plan {
  const { [hash]: _removed, ...rest } = plan.messages
  const text = message?.trim() ?? ''
  if (text === '') return _removed === undefined ? plan : { ...plan, messages: rest }
  return { ...plan, messages: { ...rest, [hash]: text } }
}

// Puts a row just above `before`, or at the bottom when there is none.
export function moveRow(plan: Plan, hash: string, before: string | null): Plan {
  if (hash === before || !plan.order.includes(hash)) return plan
  const rest = plan.order.filter((item) => item !== hash)
  const at = before === null ? rest.length : rest.indexOf(before)
  if (at < 0) return plan
  const order = [...rest.slice(0, at), hash, ...rest.slice(at)]
  return order.every((item, index) => item === plan.order[index]) ? plan : { ...plan, order }
}

export const isEdited = (plan: Plan, initial: Plan): boolean => JSON.stringify(plan) !== JSON.stringify(initial)
