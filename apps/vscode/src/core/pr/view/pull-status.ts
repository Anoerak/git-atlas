import type { PullConversation } from '../model/pull-conversation.ts'
import { tallyChecks } from '../model/pull-detail.ts'
import type { PullDetail, Reviewer } from '../model/pull-detail.ts'

export type StatusTone = 'ok' | 'bad' | 'wait' | 'none'

export interface StatusRow {
  id: 'checks' | 'review' | 'merge'
  tone: StatusTone
  title: string
  sub: string
  // A button the row offers.
  action?: 'preview-merge'
}

const names = (people: readonly Reviewer[]): string => {
  const labels = people.map((who) => who.label)
  return labels.length <= 1 ? (labels[0] ?? '') : `${labels.slice(0, -1).join(', ')} and ${labels.at(-1)}`
}

function checksRow(detail: PullDetail): StatusRow | undefined {
  const total = detail.checks.length
  if (total === 0) return undefined
  const tally = tallyChecks(detail.checks)
  const pending = tally.running + tally.queued
  if (tally.failed > 0) {
    const rest = [pending > 0 ? `${pending} still running` : '', tally.passed > 0 ? `${tally.passed} passed` : ''].filter(Boolean).join(', ')
    return { id: 'checks', tone: 'bad', title: 'Checks failed', sub: [`${tally.failed} of ${total} failed`, rest].filter(Boolean).join(', ') }
  }
  if (pending > 0) {
    return { id: 'checks', tone: 'wait', title: 'Checks running', sub: `${pending} of ${total} running${tally.passed > 0 ? `, ${tally.passed} passed` : ''}` }
  }
  return { id: 'checks', tone: 'ok', title: 'All checks passed', sub: `${total} successful ${total === 1 ? 'check' : 'checks'}` }
}

function reviewRow(detail: PullDetail): StatusRow | undefined {
  const waiting = detail.reviewers.filter((who) => who.state === 'requested')
  if (detail.review === 'approved') {
    const by = names(detail.reviewers.filter((who) => who.state === 'approved'))
    return { id: 'review', tone: 'ok', title: 'Approved', sub: by ? `by ${by}` : '' }
  }
  if (detail.review === 'changesRequested') {
    const by = names(detail.reviewers.filter((who) => who.state === 'changesRequested'))
    return { id: 'review', tone: 'bad', title: 'Changes requested', sub: by ? `by ${by}` : 'Reviewers asked for changes before it can merge.' }
  }
  if (detail.review === 'required') {
    return { id: 'review', tone: 'wait', title: 'Review required', sub: waiting.length > 0 ? `Waiting for ${names(waiting)}` : 'A review is needed before it can merge.' }
  }
  return undefined
}

function mergeRow(detail: PullDetail, conversation: PullConversation | undefined): StatusRow | undefined {
  if (detail.isDraft) return { id: 'merge', tone: 'none', title: 'Draft', sub: 'This pull request is still a draft.' }
  const status = conversation?.mergeStatus ?? 'UNKNOWN'
  if (detail.mergeable === 'conflicting' || status === 'DIRTY') {
    return { id: 'merge', tone: 'bad', title: `Conflicts with ${detail.base}`, sub: 'They must be resolved before it can merge.', action: 'preview-merge' }
  }
  if (status === 'BEHIND') return { id: 'merge', tone: 'wait', title: `Out of date with ${detail.base}`, sub: 'The branch is behind its base.' }
  if (status === 'BLOCKED') return { id: 'merge', tone: 'wait', title: 'Merging is blocked', sub: 'Required reviews or checks are missing.' }
  if (status === 'CLEAN' || detail.mergeable === 'mergeable') return { id: 'merge', tone: 'ok', title: `No conflicts with ${detail.base}`, sub: '' }
  return undefined
}

// The strip under the title: what stands between this pull request and a merge. A merged or closed one has just the outcome.
export function statusRows(detail: PullDetail, conversation: PullConversation | undefined, ago: (iso: string) => string): StatusRow[] {
  if (detail.state === 'merged') {
    const by = conversation?.mergedBy ? `by ${conversation.mergedBy}` : ''
    const when = conversation?.mergedAt ? ago(conversation.mergedAt) : ''
    return [{ id: 'merge', tone: 'ok', title: 'Merged', sub: [by, when].filter(Boolean).join(' ') }]
  }
  if (detail.state === 'closed') {
    return [{ id: 'merge', tone: 'bad', title: 'Closed without merging', sub: conversation?.closedAt ? ago(conversation.closedAt) : '' }]
  }
  return [checksRow(detail), reviewRow(detail), mergeRow(detail, conversation)].filter((row): row is StatusRow => row !== undefined)
}
