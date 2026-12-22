import type { SectionMap } from './grouping.ts'
import type { GithubNotification } from './notification.ts'

export const NEWS_KINDS = ['reviewRequested', 'checksFailing', 'changesRequested', 'unreadNotification'] as const
export type NewsKind = (typeof NEWS_KINDS)[number]

// Where an item comes from. Each source is compared with what was seen before on its own,
// because one can fail or still be loading while the other is fine.
export type NewsSource = 'pr' | 'notification'

export interface NewsItem {
  // Stable while the situation lasts, so the same item is not announced twice.
  key: string
  kind: NewsKind
  source: NewsSource
  repo: string
  number: number | undefined
  title: string
  url: string
  notification: GithubNotification | undefined
}

const threadKey = (repo: string, number: number): string => `${repo}#${number}`

// Everything that needs the user right now. A notification that repeats an item already listed is not a second
// item: the review request notification of a listed review request, and a CI run notification in a repository
// where one of my pull requests is listed as failing (those notifications carry no pull request link).
export function collectNews(sections: SectionMap | undefined, notifications: readonly GithubNotification[]): NewsItem[] {
  const items: NewsItem[] = []
  const covered = new Set<string>()
  const failingRepos = new Set<string>()
  const fromPr = (kind: NewsKind, prefix: string, pr: { repo: string; number: number; title: string; url: string }): void => {
    covered.add(threadKey(pr.repo, pr.number))
    items.push({ key: `${prefix}:${threadKey(pr.repo, pr.number)}`, kind, source: 'pr', repo: pr.repo, number: pr.number, title: pr.title, url: pr.url, notification: undefined })
  }

  for (const pr of sections?.review.prs ?? []) fromPr('reviewRequested', 'review', pr)
  for (const pr of sections?.mine.prs ?? []) {
    if (pr.checks === 'failure') {
      fromPr('checksFailing', 'failing', pr)
      failingRepos.add(pr.repo)
    }
    if (pr.review === 'changesRequested') fromPr('changesRequested', 'changes', pr)
  }
  for (const notification of notifications) {
    if (!notification.unread) continue
    if (notification.number !== undefined && covered.has(threadKey(notification.repo, notification.number))) continue
    if (notification.subjectType === 'CheckSuite' && failingRepos.has(notification.repo)) continue
    items.push({
      key: `notification:${notification.id}`, kind: 'unreadNotification', source: 'notification', repo: notification.repo,
      number: notification.number, title: notification.title, url: notification.webUrl, notification,
    })
  }
  return items
}

// What was announced or seen last time, per source. A missing source means "not seen yet".
export interface Seen {
  pr?: string[]
  notification?: string[]
}

// settled: the data is complete and can be compared. pending: loading, failed or incomplete, leave the memory alone.
// absent: the source is off (signed out, no repositories, notifications disabled), so forget it and start silently next time.
export type SourceState = 'settled' | 'pending' | 'absent'
export type SourceStates = Record<NewsSource, SourceState>

interface StoreFacts {
  status: string
  hasNotice: boolean
}

function stateOf({ status, hasNotice }: StoreFacts): SourceState {
  if (status === 'ready') return hasNotice ? 'pending' : 'settled'
  if (status === 'signedOut' || status === 'noRepos' || status === 'disabled') return 'absent'
  return 'pending'
}

// Notifications are matched against the pull request lists to avoid saying the same thing twice,
// so they wait until those lists are settled too.
export function sourceStates(pr: StoreFacts, notification: StoreFacts): SourceStates {
  const states: SourceStates = { pr: stateOf(pr), notification: stateOf(notification) }
  if (states.pr === 'pending' && states.notification === 'settled') states.notification = 'pending'
  return states
}

export function normalizeSeen(raw: unknown): Seen {
  const record = typeof raw === 'object' && raw !== null ? (raw as Record<string, unknown>) : {}
  const read = (value: unknown): string[] | undefined =>
    Array.isArray(value) ? value.filter((entry): entry is string => typeof entry === 'string') : undefined
  const seen: Seen = {}
  const pr = read(record.pr)
  const notification = read(record.notification)
  if (pr) seen.pr = pr
  if (notification) seen.notification = notification
  return seen
}

export function sameSeen(a: Seen, b: Seen): boolean {
  const same = (x: string[] | undefined, y: string[] | undefined): boolean =>
    x === y || (x !== undefined && y !== undefined && x.length === y.length && x.every((entry, index) => entry === y[index]))
  return same(a.pr, b.pr) && same(a.notification, b.notification)
}

// What is new compared with the last time, and what to remember for the next time.
// A source seen for the first time only records, so nothing is announced on the first run.
export function diffNews(items: readonly NewsItem[], seen: Seen, states: SourceStates): { fresh: NewsItem[]; next: Seen } {
  const fresh: NewsItem[] = []
  const next: Seen = { ...seen }
  for (const source of ['pr', 'notification'] as const) {
    const state = states[source]
    if (state === 'pending') continue
    if (state === 'absent') {
      delete next[source]
      continue
    }
    const current = items.filter((item) => item.source === source)
    const before = seen[source]
    if (before) {
      const known = new Set(before)
      fresh.push(...current.filter((item) => !known.has(item.key)))
    }
    next[source] = current.map((item) => item.key)
  }
  return { fresh, next }
}
