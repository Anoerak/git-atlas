import assert from 'node:assert/strict'
import { test } from 'node:test'
import { DEFAULT_VIEW } from '../../src/core/pr/model/notification-view.ts'
import type { GithubNotification } from '../../src/core/pr/model/notification.ts'
import { DEFAULT_PR_VIEW } from '../../src/core/pr/model/pr-view.ts'
import { normalizeSettings } from '../../src/core/pr/model/settings.ts'
import type { Snapshot } from '../../src/core/pr/model/snapshot.ts'
import { buildInboxPage } from '../../src/core/pr/view/inbox-page.ts'
import { buildPrPage } from '../../src/core/pr/view/pr-page.ts'
import type { PrPageInput } from '../../src/core/pr/view/pr-page.ts'
import { emptyPrData } from '../../src/core/pr/view/empty-data.ts'
import { hoursAgo, makePr, NOW } from './fixtures.ts'

const LOCAL = new Map([['acme/app', 'repo-a']])

function snapshot(): Snapshot {
  return {
    fetchedAt: NOW.toISOString(),
    host: 'github.com',
    mine: [makePr({ number: 1, title: 'Mine, green' }), makePr({ number: 2, title: 'Mine, red', checks: 'failure' }), makePr({ number: 3, title: 'A draft', isDraft: true })],
    review: [makePr({ number: 4, title: 'Please review', author: 'robin', repo: 'acme/other', review: 'required' })],
  }
}

function input(overrides: Partial<PrPageInput> = {}): PrPageInput {
  return { status: 'ready', notice: undefined, snapshot: snapshot(), settings: normalizeSettings({}), view: DEFAULT_PR_VIEW, notifications: [], repoCount: 2, localRepos: LOCAL, now: NOW, ...overrides }
}

test('the page lists each pull request in its section, in the configured order', () => {
  const page = buildPrPage(input())
  assert.deepEqual(page.sections.map((section) => section.id), ['mine', 'review', 'waiting', 'drafts', 'old'])
  assert.deepEqual(page.sections.find((section) => section.id === 'mine')?.rows.map((row) => row.number).sort(), [1, 2])
  assert.deepEqual(page.sections.find((section) => section.id === 'review')?.rows.map((row) => row.number), [4])
})

test('a pull request is listed once, under the most specific section', () => {
  const waiting = makePr({ number: 5, title: 'Waiting on others', review: 'required', hasPendingReviewRequests: true })
  const page = buildPrPage(input({ snapshot: { ...snapshot(), mine: [...snapshot().mine, waiting] } }))
  const where = (number: number) => page.sections.filter((section) => section.rows.some((row) => row.number === number)).map((section) => section.id)
  assert.deepEqual(where(5), ['waiting'])
  assert.deepEqual(where(1), ['mine'])
  assert.equal(page.scopes.all, 5)
  assert.equal(page.scopes.mine, 3)
})

test('a row knows its repository in Git Atlas, so it can be checked out and shown in the graph', () => {
  const rows = buildPrPage(input()).sections.flatMap((section) => section.rows)
  assert.equal(rows.find((row) => row.number === 1)?.repoId, 'repo-a')
  assert.equal(rows.find((row) => row.number === 4)?.repoId, null)
})

test('a row carries the clock text, so the page only prints it', () => {
  const row = buildPrPage(input()).sections.flatMap((section) => section.rows).find((item) => item.number === 1)
  assert.equal(row?.age, '2h')
  assert.equal(row?.openedAge, '5d')
  assert.ok(row?.tooltip.includes('Mine, green'))
})

test('the author shows where the option says: in the review section by default', () => {
  const rows = buildPrPage(input()).sections.flatMap((section) => section.rows)
  assert.equal(rows.find((row) => row.number === 4)?.showAuthor, true)
  assert.equal(rows.find((row) => row.number === 1)?.showAuthor, false)
  const always = buildPrPage(input({ settings: normalizeSettings({ showAuthor: 'always' }) })).sections.flatMap((section) => section.rows)
  assert.ok(always.every((row) => row.showAuthor))
})

test('the groups of the navigation are counted before any filter', () => {
  const plain = buildPrPage(input()).scopes
  const filtered = buildPrPage(input({ view: { ...DEFAULT_PR_VIEW, checks: ['failure'] } }))
  assert.equal(plain.all, 4)
  assert.equal(plain.drafts, 1)
  assert.equal(plain.need, 2)
  assert.equal(filtered.sections.flatMap((section) => section.rows).length, 1)
  assert.deepEqual(filtered.scopes, plain)
  assert.ok(filtered.filterSummary)
})

test('the filter facets list what exists with its count, and keep a chosen value that is gone', () => {
  const page = buildPrPage(input({ view: { ...DEFAULT_PR_VIEW, authors: ['nobody'] } }))
  assert.deepEqual(page.facets.checks.map((item) => [item.value, item.count]).sort(), [['failure', 1], ['success', 3]])
  assert.deepEqual(page.facets.authors.find((item) => item.value === 'nobody'), { value: 'nobody', label: 'nobody', count: 0 })
})

test('without a snapshot the page is empty but says why', () => {
  const page = buildPrPage(input({ status: 'signedOut', snapshot: undefined }))
  assert.equal(page.status, 'signedOut')
  assert.deepEqual(page.sections, [])
  assert.deepEqual(page.scopes, { need: 0, mine: 0, drafts: 0, all: 0 })
})

function thread(id: string, overrides: Partial<GithubNotification> = {}): GithubNotification {
  return { id, unread: true, reason: 'review_requested', updatedAt: hoursAgo(1), title: `Thread ${id}`, subjectType: 'PullRequest', repo: 'acme/app', webUrl: `https://example.ghe.com/acme/app/pull/${id}`, number: Number(id), ...overrides }
}

function inbox(notifications: GithubNotification[], view = DEFAULT_VIEW) {
  return buildInboxPage({ status: 'ready', notice: undefined, fetchedAt: NOW, notifications, view, localRepos: LOCAL, now: NOW })
}

test('the inbox counts unread, the ones you take part in, and all, before the filters', () => {
  const list = [thread('1'), thread('2', { unread: false, reason: 'mention' }), thread('3', { reason: 'subscribed' }), thread('4', { reason: 'manual' })]
  const page = inbox(list)
  assert.equal(page.total, 4)
  assert.equal(page.unread, 3)
  assert.equal(page.participating, 2)
  assert.equal(inbox(list, { ...DEFAULT_VIEW, unreadOnly: true }).shown, 3)
  assert.equal(inbox(list, { ...DEFAULT_VIEW, participating: true }).shown, 2)
  assert.equal(inbox(list, { ...DEFAULT_VIEW, unreadOnly: true }).total, 4)
})

test('an inbox item has its kind, its age and the repository it can open inside', () => {
  const item = inbox([thread('7', { subjectType: 'CheckSuite', number: undefined, repo: 'acme/other' }), thread('8')]).groups.flatMap((group) => group.items).find((found) => found.id === '7')
  assert.equal(item?.kind, 'ci')
  assert.equal(item?.number, null)
  assert.equal(item?.repoId, null)
  const second = inbox([thread('8')]).groups[0]?.items[0]
  assert.equal(second?.repoId, 'repo-a')
  assert.equal(second?.age, '1h')
  assert.equal(second?.reasonText, 'review requested')
})

test('the inbox groups by day by default and the empty data stands for nothing yet', () => {
  assert.equal(DEFAULT_VIEW.groupBy, 'date')
  const empty = emptyPrData(NOW)
  assert.equal(empty.pr.status, 'loading')
  assert.equal(empty.inbox.status, 'loading')
  assert.deepEqual(empty.overview, { installed: false, importable: false })
})
