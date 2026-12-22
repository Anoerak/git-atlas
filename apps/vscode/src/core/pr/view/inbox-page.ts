import { formatAge } from '../format/age.ts'
import { reasonText, typeText } from '../format/notification-text.ts'
import type { GithubNotification } from '../model/notification.ts'
import { groupNotifications, newestFirst } from '../model/notification-groups.ts'
import { describeView, filterNotifications, isFiltering, isParticipating } from '../model/notification-view.ts'
import type { NotificationView } from '../model/notification-view.ts'
import { repoLabels } from '../model/repo-label.ts'
import type { Notice } from '../model/snapshot.ts'

export type InboxStatus = 'loading' | 'disabled' | 'signedOut' | 'ready' | 'error'
export type InboxKind = 'pr' | 'issue' | 'ci' | 'release' | 'other'

export interface InboxItem {
  id: string
  unread: boolean
  reason: string
  reasonText: string
  title: string
  subjectType: string
  typeText: string
  kind: InboxKind
  repo: string
  repoLabel: string
  number: number | null
  webUrl: string
  updatedAt: string
  // How long ago it was updated, as "5m", "3h" or "2d".
  age: string
  // The repository in Git Atlas when it is open here, so the pull request or issue can open inside VS Code.
  repoId: string | null
}

export interface InboxGroup {
  key: string
  label: string
  items: InboxItem[]
}

export interface InboxFacet {
  value: string
  label: string
  count: number
}

export interface InboxPageData {
  status: InboxStatus
  notice: Notice | null
  fetchedAt: string | null
  groups: InboxGroup[]
  // Counted before the filters.
  unread: number
  total: number
  participating: number
  shown: number
  view: NotificationView
  filterSummary: string | null
  filtering: boolean
  facets: { reasons: InboxFacet[]; types: InboxFacet[]; repos: InboxFacet[] }
}

export interface InboxPageInput {
  status: InboxStatus
  notice: Notice | undefined
  fetchedAt: Date | undefined
  notifications: readonly GithubNotification[]
  view: NotificationView
  localRepos: ReadonlyMap<string, string>
  now: Date
}

const KINDS: Record<string, InboxKind> = { PullRequest: 'pr', Issue: 'issue', CheckSuite: 'ci', Release: 'release' }

function facet(values: readonly string[], chosen: readonly string[], name: (value: string) => string): InboxFacet[] {
  const counts = new Map<string, number>()
  for (const value of values) counts.set(value, (counts.get(value) ?? 0) + 1)
  for (const value of chosen) if (!counts.has(value)) counts.set(value, 0)
  return [...counts]
    .sort((left, right) => right[1] - left[1] || left[0].localeCompare(right[0]))
    .map(([value, count]) => ({ value, label: name(value), count }))
}

export function buildInboxPage(input: InboxPageInput): InboxPageData {
  const { notifications, view, now } = input
  const labels = repoLabels(notifications.map((item) => item.repo))
  const toItem = (item: GithubNotification): InboxItem => ({
    id: item.id,
    unread: item.unread,
    reason: item.reason,
    reasonText: reasonText(item.reason),
    title: item.title,
    subjectType: item.subjectType,
    typeText: typeText(item.subjectType),
    kind: KINDS[item.subjectType] ?? 'other',
    repo: item.repo,
    repoLabel: labels.get(item.repo) ?? item.repo,
    number: item.number ?? null,
    webUrl: item.webUrl,
    updatedAt: item.updatedAt,
    age: formatAge(item.updatedAt, now),
    repoId: input.localRepos.get(item.repo.toLowerCase()) ?? null,
  })

  const visible = filterNotifications(notifications, view)
  const groups = view.groupBy === 'none'
    ? [{ key: 'all', label: '', notifications: [...visible].sort(newestFirst) }]
    : groupNotifications(visible, view.groupBy, now)
  return {
    status: input.status,
    notice: input.notice ?? null,
    fetchedAt: input.fetchedAt?.toISOString() ?? null,
    groups: groups.filter((group) => group.notifications.length > 0).map((group) => ({ key: group.key, label: group.label, items: group.notifications.map(toItem) })),
    unread: notifications.filter((item) => item.unread).length,
    total: notifications.length,
    participating: notifications.filter(isParticipating).length,
    shown: visible.length,
    view,
    filterSummary: describeView(view) ?? null,
    filtering: isFiltering(view),
    facets: {
      reasons: facet(notifications.map((item) => item.reason), view.reasons, reasonText),
      types: facet(notifications.map((item) => item.subjectType), view.types, typeText),
      repos: facet(notifications.map((item) => item.repo), view.repos, (repo) => labels.get(repo) ?? repo),
    },
  }
}
