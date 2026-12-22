import type { GithubNotification } from './notification.ts'
import type { GroupBy } from './notification-view.ts'
import { repoLabels } from './repo-label.ts'

export interface NotificationGroup {
  key: string
  label: string
  notifications: GithubNotification[]
}

const DAY_MS = 86_400_000
const DATE_BUCKETS = ['Today', 'Yesterday', 'Earlier this week', 'Earlier this month', 'Older'] as const

export function newestFirst(left: GithubNotification, right: GithubNotification): number {
  const delta = Date.parse(right.updatedAt) - Date.parse(left.updatedAt)
  return delta !== 0 && !Number.isNaN(delta) ? delta : right.id.localeCompare(left.id)
}

function dateBucket(updatedAt: string, now: Date): (typeof DATE_BUCKETS)[number] {
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime()
  const age = startOfToday - Date.parse(updatedAt)
  if (Number.isNaN(age) || age < 0) return 'Today'
  if (age < DAY_MS) return 'Yesterday'
  if (age < 6 * DAY_MS) return 'Earlier this week'
  if (age < 30 * DAY_MS) return 'Earlier this month'
  return 'Older'
}

function byRepository(sorted: readonly GithubNotification[]): NotificationGroup[] {
  const byRepo = new Map<string, GithubNotification[]>()
  for (const notification of sorted) byRepo.set(notification.repo, [...(byRepo.get(notification.repo) ?? []), notification])
  const labels = repoLabels(byRepo.keys())
  return [...byRepo].map(([repo, notifications]) => ({ key: repo, label: labels.get(repo) ?? repo, notifications }))
}

function byDate(sorted: readonly GithubNotification[], now: Date): NotificationGroup[] {
  return DATE_BUCKETS.map((label) => ({ key: label, label, notifications: sorted.filter((item) => dateBucket(item.updatedAt, now) === label) })).filter(
    (group) => group.notifications.length > 0,
  )
}

// Repositories with the newest activity come first, because that is what an inbox is for.
// With no grouping there are no groups: the caller lists the notifications themselves, newest first.
export function groupNotifications(notifications: readonly GithubNotification[], groupBy: GroupBy, now: Date): NotificationGroup[] {
  const sorted = [...notifications].sort(newestFirst)
  if (groupBy === 'repository') return byRepository(sorted)
  if (groupBy === 'date') return byDate(sorted, now)
  return []
}
