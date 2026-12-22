import type { PullState } from './pull-detail.ts'

export interface PullLabel {
  name: string
  // Six hex digits as GitHub sends them, or empty.
  color: string
}

// `html` is the `bodyHTML` GitHub made from the markdown; the page still cleans it before it is shown.
export interface PullComment {
  id: string
  author: string
  avatarUrl: string
  // Member, Owner, Collaborator, Contributor; empty when GitHub says nothing useful.
  association: string
  createdAt: string
  html: string
  url: string
  // Only on a comment in a review thread: the lines of the diff it is about.
  diffHunk: string
  // The review a comment of a thread was made in, so the thread can be shown under it; empty when GitHub did not say.
  reviewId: string
}

export type ReviewVerdict = 'approved' | 'changesRequested' | 'commented' | 'dismissed' | 'pending'

export interface PullReview {
  id: string
  author: string
  avatarUrl: string
  verdict: ReviewVerdict
  submittedAt: string
  html: string
  url: string
}

export interface ReviewThread {
  id: string
  path: string
  line: number | undefined
  isResolved: boolean
  isOutdated: boolean
  comments: PullComment[]
}

// The description, the comments, the reviews and their threads, and the merge state of one pull request.
export interface PullConversation {
  repo: string
  number: number
  title: string
  url: string
  state: PullState
  isDraft: boolean
  author: string
  avatarUrl: string
  createdAt: string
  mergedAt: string | undefined
  closedAt: string | undefined
  mergedBy: string | undefined
  branch: string
  base: string
  commitCount: number
  // The abbreviated hashes of the first commits, for the line that says they were pushed.
  commitHashes: string[]
  descriptionHtml: string
  labels: PullLabel[]
  assignees: string[]
  // GitHub's mergeStateStatus: CLEAN, BEHIND, BLOCKED, DIRTY, DRAFT, HAS_HOOKS, UNSTABLE or UNKNOWN.
  mergeStatus: string
  comments: PullComment[]
  commentCount: number
  reviews: PullReview[]
  reviewCount: number
  threads: ReviewThread[]
  threadCount: number
}
