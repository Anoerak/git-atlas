import type { PlanStep, RebaseCheck } from '../model/rebase.ts'
import type { PlanSummary } from './groups.ts'
import type { CommitIndex } from './plan.ts'

export type Tone = 'neutral' | 'warn' | 'squash' | 'reword'

export interface SummaryTag {
  icon: string
  tone: Tone
  text: string
}

const plural = (count: number, one: string, many: string): string => `${count} ${count === 1 ? one : many}`

export function headline(summary: PlanSummary): string {
  if (summary.result === summary.total) return plural(summary.total, 'commit', 'commits')
  return `${plural(summary.total, 'commit', 'commits')} become ${summary.result}`
}

// The first step the check says would stop the rebase, as a sentence.
export function stopText(check: RebaseCheck | null, steps: readonly PlanStep[], index: CommitIndex): string | null {
  const stopped = check?.steps.find((step) => step.state === 'conflict')
  if (!stopped) return null
  const last = steps.filter((step) => step.action !== 'drop').at(-1)
  const where = last?.hash === stopped.hash ? 'the last commit' : (index.get(stopped.hash)?.subject ?? stopped.hash.slice(0, 7))
  const files = stopped.files.slice(0, 2).join(', ')
  return `Would stop at ${where}${files ? `: ${files}${stopped.files.length > 2 ? ` and ${stopped.files.length - 2} more` : ''}` : ''}`
}

export interface SummaryInput {
  summary: PlanSummary
  check: RebaseCheck | null
  checking: boolean
  steps: readonly PlanStep[]
  index: CommitIndex
  pushed: number
  upstream: string | null
  edited: boolean
}

export function summaryTags(input: SummaryInput): SummaryTag[] {
  const { summary } = input
  const tags: SummaryTag[] = []
  if (summary.squashed > 0) tags.push({ icon: 'merge', tone: 'squash', text: `${summary.squashed} squashed` })
  if (summary.reworded > 0) tags.push({ icon: 'edit', tone: 'reword', text: `${summary.reworded} reworded` })
  if (summary.dropped > 0) tags.push({ icon: 'trash', tone: 'neutral', text: `${summary.dropped} dropped` })
  if (summary.edits > 0) tags.push({ icon: 'file', tone: 'neutral', text: `${plural(summary.edits, 'stop', 'stops')} to edit` })
  if (!input.edited) tags.push({ icon: 'check', tone: 'neutral', text: 'No change to the plan yet' })
  const stop = stopText(input.check, input.steps, input.index)
  if (stop) tags.push({ icon: 'warn', tone: 'warn', text: stop })
  else if (input.checking) tags.push({ icon: 'sync', tone: 'neutral', text: 'Checking for conflicts' })
  else if (input.check && !input.check.supported) tags.push({ icon: 'warn', tone: 'neutral', text: 'This version of git cannot check for conflicts' })
  else if (input.check?.error) tags.push({ icon: 'warn', tone: 'warn', text: input.check.error })
  else if (input.check) tags.push({ icon: 'check', tone: 'neutral', text: 'No conflicts expected' })
  if (input.pushed > 0 && input.upstream) tags.push({ icon: 'cloud', tone: 'neutral', text: `${input.pushed} ${input.pushed === 1 ? 'is' : 'are'} already on origin` })
  return tags
}
