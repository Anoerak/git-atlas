import type { PullRequest } from '../model/pull-request.ts'

// Where a pull request is in its life, which is what the row icon shows. CI and conflicts are separate.
export type PrState = 'draft' | 'waiting' | 'changesRequested' | 'approved' | 'open'

export const PR_STATE_TEXT: Record<PrState, string> = {
  draft: 'Draft',
  waiting: 'Waiting for review',
  changesRequested: 'Changes requested',
  approved: 'Approved',
  open: 'Open',
}

// A draft is not up for review yet, so it comes first. "Open" is a pull request nobody was asked to review.
export function prState(pr: PullRequest): PrState {
  if (pr.isDraft) return 'draft'
  if (pr.review === 'changesRequested') return 'changesRequested'
  if (pr.review === 'approved') return 'approved'
  if (pr.review === 'required' || pr.hasPendingReviewRequests) return 'waiting'
  return 'open'
}
