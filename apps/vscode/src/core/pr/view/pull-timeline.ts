import type { PullComment, PullConversation, PullReview, ReviewThread } from '../model/pull-conversation.ts'

export type TimelineEntry =
  | { kind: 'comment'; date: string; comment: PullComment }
  // The threads a review started are shown right under it.
  | { kind: 'review'; date: string; review: PullReview; threads: ReviewThread[] }
  | { kind: 'thread'; date: string; thread: ReviewThread }

const KIND_ORDER = { comment: 0, review: 1, thread: 2 } as const

const timeOf = (iso: string): number => {
  const time = Date.parse(iso)
  return Number.isNaN(time) ? 0 : time
}

// Comments, reviews and review threads in the order they happened, and how many GitHub has that were not read.
export function buildTimeline(conversation: PullConversation): { entries: TimelineEntry[]; hidden: number } {
  const threadsOf = new Map<string, ReviewThread[]>()
  const reviewIds = new Set(conversation.reviews.map((review) => review.id))
  const loose: ReviewThread[] = []
  for (const thread of conversation.threads) {
    const reviewId = thread.comments[0]?.reviewId ?? ''
    if (reviewIds.has(reviewId)) threadsOf.set(reviewId, [...(threadsOf.get(reviewId) ?? []), thread])
    else loose.push(thread)
  }
  const entries: TimelineEntry[] = [
    ...conversation.comments.map((comment): TimelineEntry => ({ kind: 'comment', date: comment.createdAt, comment })),
    ...conversation.reviews.map((review): TimelineEntry => ({ kind: 'review', date: review.submittedAt, review, threads: threadsOf.get(review.id) ?? [] })),
    ...loose.map((thread): TimelineEntry => ({ kind: 'thread', date: thread.comments[0]?.createdAt ?? '', thread })),
  ]
  entries.sort((a, b) => timeOf(a.date) - timeOf(b.date) || KIND_ORDER[a.kind] - KIND_ORDER[b.kind])
  const missing = (total: number, read: number): number => Math.max(0, total - read)
  const hidden =
    missing(conversation.commentCount, conversation.comments.length) +
    missing(conversation.reviewCount, conversation.reviews.length) +
    missing(conversation.threadCount, conversation.threads.length)
  return { entries, hidden }
}

// The pull request's own author is marked as such; otherwise the role GitHub gives, if any.
export function roleOf(author: string, association: string, pullAuthor: string): string {
  return author === pullAuthor ? 'Author' : association
}

// Review threads by file, each with the line it hangs on: the diff shows them under that line.
export function threadsByPath(threads: readonly ReviewThread[]): Map<string, ReviewThread[]> {
  const byPath = new Map<string, ReviewThread[]>()
  for (const thread of threads) byPath.set(thread.path, [...(byPath.get(thread.path) ?? []), thread])
  return byPath
}
