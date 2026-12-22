// A stand-in for the pull request hub in the browser harness: invented pull requests and notifications of the
// harness repository, kept in memory, so filters, Done and Undo can be tried without GitHub.
import { DEFAULT_VIEW, normalizeView } from '../../src/core/pr/model/notification-view.ts'
import type { NotificationView } from '../../src/core/pr/model/notification-view.ts'
import type { GithubNotification } from '../../src/core/pr/model/notification.ts'
import { DEFAULT_PR_VIEW, normalizePrView } from '../../src/core/pr/model/pr-view.ts'
import type { PrView } from '../../src/core/pr/model/pr-view.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { normalizeSettings } from '../../src/core/pr/model/settings.ts'
import { buildInboxPage } from '../../src/core/pr/view/inbox-page.ts'
import type { PrData } from '../../src/core/pr/view/pr-data.ts'
import type { PullParts } from '../../src/core/pr/view/pull-data.ts'
import { buildPrPage } from '../../src/core/pr/view/pr-page.ts'
import type { PullRequests } from '../../src/host/pr/pull-requests.ts'
import { pageFixture, patchFixture } from './pr-fixtures.ts'

const HOST = 'github.com'
const ago = (minutes: number): string => new Date(Date.now() - minutes * 60_000).toISOString()

function pr(number: number, repo: string, title: string, branch: string, author: string, minutes: number, extra: Partial<PullRequest> = {}): PullRequest {
  return {
    number, title, repo: `lumen-labs/${repo}`, url: `https://${HOST}/lumen-labs/${repo}/pull/${number}`, isDraft: false, createdAt: ago(minutes + 3000), updatedAt: ago(minutes), author, authorIsBot: false, branch,
    isCrossRepository: false, labels: [], mergeable: 'mergeable', checks: 'success', checkCounts: undefined, review: 'none', hasPendingReviewRequests: false, ...extra,
  }
}

const MINE: PullRequest[] = [
  pr(421, 'harbor-api', 'Add sliding-window rate limiter with per-key quotas', 'feature/rate-limiter', 'mira', 120, { checks: 'pending', checkCounts: { passed: 2, failed: 0, pending: 3 }, mergeable: 'conflicting', hasPendingReviewRequests: true, review: 'required', labels: ['backend', 'needs-docs'] }),
  pr(88, 'pixel-forge', 'Replace the sprite packer with a streaming one', 'feature/stream-packer', 'mira', 300, { checks: 'failure', checkCounts: { passed: 3, failed: 1, pending: 0 }, review: 'changesRequested' }),
  pr(422, 'harbor-api', 'Cache the pricing lookup per tenant', 'perf/pricing-cache', 'mira', 2880, { checkCounts: { passed: 5, failed: 0, pending: 0 }, review: 'approved' }),
  pr(415, 'harbor-api', 'Document webhook retry policy', 'docs/webhook-retries', 'mira', 4320, { isDraft: true, checks: 'none' }),
]
const REVIEW: PullRequest[] = [
  pr(231, 'copper-ui', 'Fix the focus ring on the date picker', 'fix/date-picker-focus', 'devon', 21, { checkCounts: { passed: 4, failed: 0, pending: 0 }, review: 'required', hasPendingReviewRequests: true }),
  pr(229, 'copper-ui', 'Add a compact density to the data table', 'feature/table-density', 'tomas', 60, { checkCounts: { passed: 4, failed: 0, pending: 0 }, review: 'required', hasPendingReviewRequests: true }),
  pr(426, 'harbor-api', 'Revoke refresh tokens on password reset', 'fix/refresh-revoke', 'priya', 180, { checks: 'failure', checkCounts: { passed: 4, failed: 1, pending: 0 }, review: 'required', hasPendingReviewRequests: true }),
]

function thread(id: string, unread: boolean, subjectType: string, repo: string, number: number | undefined, title: string, reason: string, minutes: number): GithubNotification {
  const kind = subjectType === 'Issue' ? 'issues' : 'pull'
  return { id, unread, reason, updatedAt: ago(minutes), title, subjectType, repo: `lumen-labs/${repo}`, webUrl: `https://${HOST}/lumen-labs/${repo}/${kind}/${number ?? ''}`, number }
}

const THREADS: GithubNotification[] = [
  thread('4', true, 'PullRequest', 'harbor-api', 418, 'Add device authorization endpoint (RFC 8628)', 'author', 12),
  thread('1', true, 'PullRequest', 'copper-ui', 231, 'Fix the focus ring on the date picker', 'review_requested', 21),
  thread('3', true, 'Issue', 'harbor-api', 41, 'Retry budget is ignored for bulk exports', 'mention', 190),
  thread('2', true, 'CheckSuite', 'pixel-forge', undefined, 'CI failed on feature/stream-packer', 'ci_activity', 300),
  thread('5', false, 'PullRequest', 'copper-ui', 226, 'Rename the density tokens', 'assign', 1500),
  thread('6', false, 'Release', 'harbor-api', undefined, 'Release v2.8.0-rc.1', 'subscribed', 4320),
  thread('7', false, 'Issue', 'pixel-forge', 37, 'Sprite sheets larger than 8k fail to pack', 'subscribed', 5760),
]

export interface HubOptions {
  // The registry id of the harness repository, so its pull requests can be shown in the graph.
  repoId: string
  // Called with the new data whenever it changes, as the extension does through its hub.
  push: (data: PrData) => void
  // PR Overview notice: installed and importable, to look at the settings banner.
  overview?: { installed: boolean; importable: boolean }
}

export function harnessPull(options: HubOptions): PullRequests {
  let view: PrView = DEFAULT_PR_VIEW
  let notificationView: NotificationView = DEFAULT_VIEW
  let threads = THREADS
  const hidden = new Set<string>()
  const local = new Map([['lumen-labs/harbor-api', options.repoId]])
  const data = (): PrData => ({
    pr: buildPrPage({ status: 'ready', notice: undefined, snapshot: { fetchedAt: new Date().toISOString(), host: HOST, mine: MINE, review: REVIEW }, settings: normalizeSettings({}), view, notifications: threads, repoCount: 3, localRepos: local, now: new Date() }),
    inbox: buildInboxPage({ status: 'ready', notice: undefined, fetchedAt: new Date(), notifications: threads.filter((item) => !hidden.has(item.id)), view: notificationView, localRepos: local, now: new Date() }),
    overview: options.overview ?? { installed: true, importable: true },
  })
  const publish = (): void => options.push(data())
  const later = async (): Promise<void> => publish()
  return {
    data,
    store: { refresh: later, local: [] },
    details: { page: async (repo: string, number: number, parts: PullParts) => pageFixture(repo, number, parts), patches: async (repo: string, number: number) => patchFixture(repo, number) },
    views: { set: (change: Partial<PrView>) => { view = normalizePrView({ ...view, ...change }); publish() } },
    notifications: {
      refresh: later,
      setView: (change: Partial<NotificationView>) => { notificationView = normalizeView({ ...notificationView, ...change }); publish() },
      markRead: async (id: string) => { threads = threads.map((item) => (item.id === id ? { ...item, unread: false } : item)); publish() },
      queueDone: (id: string) => { hidden.add(id); publish() },
      undoDone: (id: string) => { hidden.delete(id); publish() },
      mute: async (id: string) => { hidden.add(id); publish() },
      markAllRead: async () => { threads = threads.map((item) => ({ ...item, unread: false })); publish() },
      get all() { return threads.filter((item) => !hidden.has(item.id)) },
    },
  } as unknown as PullRequests
}
