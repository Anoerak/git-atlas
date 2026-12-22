import type { GithubNotification } from '../model/notification.ts'
import { formatAge } from './age.ts'
import { DIM_COLOR } from './icons.ts'
import type { IconSpec } from './icons.ts'

const REASON_TEXT: Record<string, string> = {
  approval_requested: 'approval requested',
  assign: 'assigned to you',
  author: 'you opened it',
  ci_activity: 'CI activity',
  comment: 'new comment',
  invitation: 'invitation',
  manual: 'you subscribed',
  mention: 'mentioned you',
  review_requested: 'review requested',
  security_alert: 'security alert',
  state_change: 'state changed',
  subscribed: 'you are watching',
  team_mention: 'your team was mentioned',
}

const TYPE_ICON: Record<string, string> = {
  PullRequest: 'git-pull-request',
  Issue: 'issue-opened',
  CheckSuite: 'play-circle',
  Commit: 'git-commit',
  Release: 'tag',
  Discussion: 'comment-discussion',
}

const TYPE_TEXT: Record<string, string> = {
  PullRequest: 'Pull request',
  Issue: 'Issue',
  CheckSuite: 'CI run',
  Commit: 'Commit',
  Release: 'Release',
  Discussion: 'Discussion',
}

export function reasonText(reason: string): string {
  return REASON_TEXT[reason] ?? (reason.replaceAll('_', ' ') || 'notification')
}

export function typeText(subjectType: string): string {
  return TYPE_TEXT[subjectType] ?? subjectType
}

// Unread ones are blue, read ones fade out. The label fades too, see ui/decorations.ts.
export function notificationIcon(notification: GithubNotification): IconSpec {
  return { id: TYPE_ICON[notification.subjectType] ?? 'bell', color: notification.unread ? 'charts.blue' : DIM_COLOR }
}

export function notificationLabel(notification: GithubNotification): string {
  return notification.number === undefined ? notification.title : `#${notification.number} ${notification.title}`
}

// The repository is part of the description only when the rows are not grouped under it.
export function notificationDescription(notification: GithubNotification, now: Date, repoLabel?: string): string {
  return [repoLabel ?? '', reasonText(notification.reason), formatAge(notification.updatedAt, now)].filter(Boolean).join(' · ')
}

export function notificationTooltip(notification: GithubNotification): string {
  const number = notification.number ? ` #${notification.number}` : ''
  return [
    notification.title,
    `${typeText(notification.subjectType)}${number} · ${notification.repo}`,
    `Reason: ${reasonText(notification.reason)}`,
    notification.unread ? 'Unread' : 'Read',
  ].join('\n')
}
