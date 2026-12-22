import type { SectionMap } from './grouping.ts'
import type { GithubNotification } from './notification.ts'
import { needsAttention } from './pr-view.ts'

// What is waiting for the user, counted once however many places mention it.
export interface Attention {
  total: number
  // Pull requests someone asked me to review.
  reviewRequests: number
  // My own open pull requests with failing checks, requested changes or a merge conflict.
  needsAttention: number
  // Unread notifications that are not about one of the pull requests above.
  otherUnread: number
}

// Pull requests and issues share one number sequence per repository, so this names a thread uniquely.
function threadKey(repo: string, number: number): string {
  return `${repo}#${number}`
}

// A review request is both a pull request in "Waiting for my review" and a notification about it, so the
// notification is not counted again. Unread notifications about anything else are added one by one.
export function summarizeAttention(sections: SectionMap | undefined, notifications: readonly GithubNotification[]): Attention {
  const review = sections?.review.prs ?? []
  const attention = (sections?.mine.prs ?? []).filter(needsAttention)
  const counted = new Set([...review, ...attention].map((pr) => threadKey(pr.repo, pr.number)))

  const others = new Set<string>()
  for (const notification of notifications) {
    if (!notification.unread) continue
    const key = notification.number === undefined ? `notification:${notification.id}` : threadKey(notification.repo, notification.number)
    if (!counted.has(key)) others.add(key)
  }
  return { total: counted.size + others.size, reviewRequests: review.length, needsAttention: attention.length, otherUnread: others.size }
}
