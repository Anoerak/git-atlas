import { reasonText, typeText } from '../format/notification-text.ts'
import type { GithubNotification } from './notification.ts'

export const GROUP_BY_VALUES = ['repository', 'date', 'none'] as const
export type GroupBy = (typeof GROUP_BY_VALUES)[number]

// What the user chose to see. An empty list means "do not filter on this".
export interface NotificationView {
  unreadOnly: boolean
  // Only what the user takes part in: not the threads they merely watch.
  participating: boolean
  reasons: string[]
  types: string[]
  repos: string[]
  groupBy: GroupBy
}

export const DEFAULT_VIEW: NotificationView = { unreadOnly: false, participating: false, reasons: [], types: [], repos: [], groupBy: 'date' }

function readStrings(value: unknown): string[] {
  return Array.isArray(value) ? [...new Set(value.filter((item): item is string => typeof item === 'string' && item !== ''))] : []
}

// Reads what was saved earlier, which may be missing, old or damaged.
export function normalizeView(raw: unknown): NotificationView {
  const record = typeof raw === 'object' && raw !== null ? (raw as Record<string, unknown>) : {}
  const groupBy = GROUP_BY_VALUES.find((candidate) => candidate === record.groupBy)
  return {
    unreadOnly: record.unreadOnly === true,
    participating: record.participating === true,
    reasons: readStrings(record.reasons),
    types: readStrings(record.types),
    repos: readStrings(record.repos),
    groupBy: groupBy ?? DEFAULT_VIEW.groupBy,
  }
}

export function isFiltering(view: NotificationView): boolean {
  return view.unreadOnly || view.participating || view.reasons.length > 0 || view.types.length > 0 || view.repos.length > 0
}

// Watching a repository or subscribing to a thread by hand does not make you a participant of it.
const WATCHING_REASONS: readonly string[] = ['subscribed', 'manual']

export const isParticipatingReason = (reason: string): boolean => !WATCHING_REASONS.includes(reason)

export function isParticipating(item: GithubNotification): boolean {
  return isParticipatingReason(item.reason)
}

// Within one kind of filter any value matches; across kinds all of them must.
export function filterNotifications(notifications: readonly GithubNotification[], view: NotificationView): GithubNotification[] {
  const matches = (values: readonly string[], value: string): boolean => values.length === 0 || values.includes(value)
  return notifications.filter(
    (item) =>
      (!view.unreadOnly || item.unread) &&
      (!view.participating || isParticipating(item)) &&
      matches(view.reasons, item.reason) &&
      matches(view.types, item.subjectType) &&
      matches(view.repos, item.repo),
  )
}

function summarize(values: readonly string[], plural: string, name: (value: string) => string): string {
  return values.length <= 2 ? values.map(name).join(', ') : `${values.length} ${plural}`
}

// One short line for the pane header, such as "Unread · assigned to you, mentioned you".
export function describeView(view: NotificationView): string | undefined {
  const parts = [
    view.unreadOnly ? 'Unread' : '',
    view.participating ? 'Participating' : '',
    view.reasons.length > 0 ? summarize(view.reasons, 'reasons', reasonText) : '',
    view.types.length > 0 ? summarize(view.types, 'types', typeText) : '',
    view.repos.length > 0 ? summarize(view.repos, 'repositories', (repo) => repo.split('/').pop() ?? repo) : '',
  ].filter(Boolean)
  return parts.length > 0 ? parts.join(' · ') : undefined
}
