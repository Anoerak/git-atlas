export type ChecksState = 'success' | 'failure' | 'pending' | 'none'
export type ReviewState = 'approved' | 'changesRequested' | 'required' | 'none'
export type MergeableState = 'mergeable' | 'conflicting' | 'unknown'

export interface CheckCounts {
  passed: number
  failed: number
  pending: number
}

export interface PullRequest {
  number: number
  title: string
  url: string
  repo: string
  isDraft: boolean
  createdAt: string
  updatedAt: string
  author: string
  authorIsBot: boolean
  branch: string
  isCrossRepository: boolean
  labels: string[]
  mergeable: MergeableState
  checks: ChecksState
  checkCounts: CheckCounts | undefined
  review: ReviewState
  hasPendingReviewRequests: boolean
}
