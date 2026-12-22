import type { Attention } from '../model/attention.ts'

const plural = (count: number, one: string, many: string): string => (count === 1 ? one : many)

// For the badge tooltip: "3 need you: 2 waiting for your review, 1 other unread notification".
export function attentionText(attention: Attention): string | undefined {
  if (attention.total === 0) return undefined
  const { reviewRequests, needsAttention, otherUnread } = attention
  const pullRequestParts = reviewRequests + needsAttention
  const parts = [
    reviewRequests > 0 ? `${reviewRequests} waiting for your review` : '',
    needsAttention > 0 ? `${needsAttention} of your pull requests ${plural(needsAttention, 'needs', 'need')} attention` : '',
    otherUnread > 0 ? `${otherUnread} ${pullRequestParts > 0 ? 'other ' : ''}unread ${plural(otherUnread, 'notification', 'notifications')}` : '',
  ]
  return `${attention.total} ${plural(attention.total, 'needs', 'need')} you: ${parts.filter(Boolean).join(', ')}`
}
