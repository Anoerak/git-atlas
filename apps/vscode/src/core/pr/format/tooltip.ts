import type { CheckCounts, ChecksState, MergeableState, PullRequest, ReviewState } from '../model/pull-request.ts'
import { PR_STATE_TEXT, prState } from './pr-state.ts'

const MERGEABLE_TEXT: Record<MergeableState, string> = {
  mergeable: 'no conflicts',
  conflicting: 'has conflicts',
  unknown: 'not computed yet',
}

const REVIEW_TEXT: Record<ReviewState, string> = {
  approved: 'approved',
  changesRequested: 'changes requested',
  required: 'review required',
  none: 'no decision',
}

const CHECKS_TEXT: Record<ChecksState, string> = {
  success: 'all passing',
  failure: 'failing',
  pending: 'pending',
  none: 'none',
}

function describeCounts(counts: CheckCounts): string {
  const parts = [
    counts.passed > 0 ? `${counts.passed} passed` : '',
    counts.failed > 0 ? `${counts.failed} failed` : '',
    counts.pending > 0 ? `${counts.pending} pending` : '',
  ]
  return parts.filter(Boolean).join(', ')
}

export function describeChecks(pr: PullRequest): string {
  const counts = pr.checkCounts ? describeCounts(pr.checkCounts) : ''
  return counts ? `${CHECKS_TEXT[pr.checks]} (${counts})` : CHECKS_TEXT[pr.checks]
}

export function buildTooltip(pr: PullRequest): string {
  const lines = [
    `#${pr.number} ${pr.title}`,
    `${pr.repo} · ${pr.branch || 'unknown branch'} · by ${pr.author}`,
    `Status: ${PR_STATE_TEXT[prState(pr)]}`,
    pr.labels.length > 0 ? `Labels: ${pr.labels.join(', ')}` : '',
    `Mergeable: ${MERGEABLE_TEXT[pr.mergeable]}`,
    `Checks: ${describeChecks(pr)}`,
    `Review: ${REVIEW_TEXT[pr.review]}${pr.hasPendingReviewRequests ? ', review requested' : ''}`,
  ]
  return lines.filter(Boolean).join('\n')
}
