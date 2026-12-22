import assert from 'node:assert/strict'
import { test } from 'node:test'
import { describeNews } from '../../src/core/pr/format/news-text.ts'
import { collectNews, diffNews, normalizeSeen, sameSeen, sourceStates } from '../../src/core/pr/model/news.ts'
import type { NewsItem, SourceStates } from '../../src/core/pr/model/news.ts'
import { groupPullRequests } from '../../src/core/pr/model/grouping.ts'
import type { GithubNotification } from '../../src/core/pr/model/notification.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { normalizeSettings } from '../../src/core/pr/model/settings.ts'
import { makePr, NOW } from './fixtures.ts'

function note(overrides: Partial<GithubNotification> = {}): GithubNotification {
  return {
    id: '1', unread: true, reason: 'mention', updatedAt: NOW.toISOString(), title: 'Thread', subjectType: 'Issue',
    repo: 'acme/app', webUrl: 'https://example.ghe.com/acme/app/issues/9', number: 9, ...overrides,
  }
}

const sections = (mine: PullRequest[], review: PullRequest[] = []) => groupPullRequests({ mine, review }, { staleDays: 30, ignoreBots: false, now: NOW })
const keys = (items: readonly NewsItem[]) => items.map((item) => item.key)
const settled: SourceStates = { pr: 'settled', notification: 'settled' }

test('every kind of news has a stable key', () => {
  const items = collectNews(
    sections(
      [makePr({ number: 1, checks: 'failure' }), makePr({ number: 2, review: 'changesRequested' }), makePr({ number: 3, checks: 'success', review: 'approved' })],
      [makePr({ number: 10, repo: 'lumen-labs/copper-ui' })],
    ),
    [note({ id: '7' }), note({ id: '8', unread: false })],
  )
  assert.deepEqual(keys(items).sort(), ['changes:acme/app#2', 'failing:acme/app#1', 'notification:7', 'review:lumen-labs/copper-ui#10'])
  assert.deepEqual(items.map((item) => item.source).sort(), ['notification', 'pr', 'pr', 'pr'])
})

test('a pull request that fails and has changes requested gives two items', () => {
  assert.deepEqual(keys(collectNews(sections([makePr({ number: 1, checks: 'failure', review: 'changesRequested' })]), [])), [
    'failing:acme/app#1', 'changes:acme/app#1',
  ])
})

test('a conflict alone is not news, and a notification about it still is', () => {
  const items = collectNews(sections([makePr({ number: 4, mergeable: 'conflicting' })]), [note({ id: '5', subjectType: 'PullRequest', number: 4 })])
  assert.deepEqual(keys(items), ['notification:5'])
})

test('a notification about a pull request that is already an item is not a second item', () => {
  const items = collectNews(
    sections([makePr({ number: 1, checks: 'failure' })], [makePr({ number: 10 })]),
    [note({ id: '1', subjectType: 'PullRequest', number: 10 }), note({ id: '2', subjectType: 'PullRequest', number: 1 }), note({ id: '3', subjectType: 'PullRequest', number: 99 })],
  )
  assert.deepEqual(keys(items), ['review:acme/app#10', 'failing:acme/app#1', 'notification:3'])
})

test('a CI run notification is dropped only where one of my pull requests is listed as failing', () => {
  const ci = (id: string, repo: string) => note({ id, subjectType: 'CheckSuite', number: undefined, repo, reason: 'ci_activity' })
  const items = collectNews(sections([makePr({ number: 1, checks: 'failure' })]), [ci('1', 'acme/app'), ci('2', 'lumen-labs/copper-ui')])
  assert.deepEqual(keys(items), ['failing:acme/app#1', 'notification:2'])
})

test('without pull request data the notifications still count', () => {
  assert.deepEqual(keys(collectNews(undefined, [note({ id: '7' })])), ['notification:7'])
})

test('the first time a source is seen it only records', () => {
  const items = collectNews(sections([makePr({ number: 1, checks: 'failure' })]), [note({ id: '7' })])
  const { fresh, next } = diffNews(items, {}, settled)
  assert.deepEqual(fresh, [])
  assert.deepEqual(next, { pr: ['failing:acme/app#1'], notification: ['notification:7'] })
})

test('only what was not seen before is fresh', () => {
  const before = collectNews(sections([makePr({ number: 1, checks: 'failure' })]), [note({ id: '7' })])
  const seen = diffNews(before, {}, settled).next
  const after = collectNews(
    sections([makePr({ number: 1, checks: 'failure' }), makePr({ number: 2, review: 'changesRequested' })], [makePr({ number: 10 })]),
    [note({ id: '7' }), note({ id: '8' })],
  )
  const { fresh, next } = diffNews(after, seen, settled)
  assert.deepEqual(keys(fresh), ['review:acme/app#10', 'changes:acme/app#2', 'notification:8'])
  assert.deepEqual(diffNews(after, next, settled).fresh, [])
})

test('an item that went away and comes back is announced again', () => {
  const failing = collectNews(sections([makePr({ number: 1, checks: 'failure' })]), [])
  const passing = collectNews(sections([makePr({ number: 1, checks: 'success' })]), [])
  let seen = diffNews(failing, {}, settled).next
  seen = diffNews(passing, seen, settled).next
  assert.deepEqual(keys(diffNews(failing, seen, settled).fresh), ['failing:acme/app#1'])
})

test('a pending source keeps its memory and announces nothing', () => {
  const seen = { pr: ['failing:acme/app#1'], notification: ['notification:7'] }
  const items = collectNews(sections([makePr({ number: 2, checks: 'failure' })]), [note({ id: '8' })])
  const { fresh, next } = diffNews(items, seen, { pr: 'pending', notification: 'settled' })
  assert.deepEqual(keys(fresh), ['notification:8'])
  assert.deepEqual(next, { pr: seen.pr, notification: ['notification:8'] })
})

test('an absent source forgets, so turning it back on is silent', () => {
  const seen = { pr: ['failing:acme/app#1'], notification: ['notification:7'] }
  const { fresh, next } = diffNews([], seen, { pr: 'settled', notification: 'absent' })
  assert.deepEqual(fresh, [])
  assert.deepEqual(next, { pr: [] })
  const back = diffNews(collectNews(undefined, [note({ id: '7' })]), next, settled)
  assert.deepEqual(back.fresh, [])
})

test('source states: ready is settled, a notice or an error is pending, a source that is off is absent', () => {
  const ok = { status: 'ready', hasNotice: false }
  assert.deepEqual(sourceStates(ok, ok), { pr: 'settled', notification: 'settled' })
  assert.deepEqual(sourceStates({ status: 'ready', hasNotice: true }, ok), { pr: 'pending', notification: 'pending' })
  assert.deepEqual(sourceStates(ok, { status: 'ready', hasNotice: true }), { pr: 'settled', notification: 'pending' })
  assert.deepEqual(sourceStates({ status: 'loading', hasNotice: true }, { status: 'error', hasNotice: true }), { pr: 'pending', notification: 'pending' })
  assert.deepEqual(sourceStates({ status: 'noRepos', hasNotice: false }, { status: 'disabled', hasNotice: false }), { pr: 'absent', notification: 'absent' })
  assert.deepEqual(sourceStates({ status: 'signedOut', hasNotice: false }, ok), { pr: 'absent', notification: 'settled' })
})

test('the stored memory is cleaned up', () => {
  assert.deepEqual(normalizeSeen(undefined), {})
  assert.deepEqual(normalizeSeen({ pr: ['a', 1, 'b'], notification: 'x' }), { pr: ['a', 'b'] })
  assert.ok(sameSeen({ pr: ['a'] }, { pr: ['a'] }))
  assert.ok(!sameSeen({ pr: ['a'] }, { pr: ['a'], notification: [] }))
  assert.ok(!sameSeen({ pr: ['a'] }, { pr: ['b'] }))
})

test('one item gets a message of its own, severity follows what happened', () => {
  const [review] = collectNews(sections([], [makePr({ number: 10, title: 'Add retries' })]), [])
  assert.deepEqual(describeNews([review!]), { message: 'Review requested: #10 Add retries (app)', severity: 'info', single: review })
  const [failing] = collectNews(sections([makePr({ number: 1, title: 'Fix cache', checks: 'failure' })]), [])
  assert.equal(describeNews([failing!])?.message, 'Checks are failing: #1 Fix cache (app)')
  assert.equal(describeNews([failing!])?.severity, 'warning')
  const [changes] = collectNews(sections([makePr({ number: 2, title: 'Fix cache', review: 'changesRequested' })]), [])
  assert.equal(describeNews([changes!])?.message, 'Changes requested: #2 Fix cache (app)')
  const [mention] = collectNews(undefined, [note({ id: '7', title: 'Token refresh fails', reason: 'mention' })])
  assert.equal(describeNews([mention!])?.message, 'New notification: #9 Token refresh fails (app), mentioned you')
})

test('several items make one message that counts them', () => {
  const items = collectNews(
    sections([makePr({ number: 1, checks: 'failure' }), makePr({ number: 2, review: 'changesRequested' })], [makePr({ number: 10 }), makePr({ number: 11 })]),
    [note({ id: '7' }), note({ id: '8' }), note({ id: '9' })],
  )
  const toast = describeNews(items)
  assert.equal(toast?.message, '7 new things need you: 2 review requests, 1 with failing checks, 1 with changes requested, 3 notifications')
  assert.equal(toast?.severity, 'warning')
  assert.equal(toast?.single, undefined)
  assert.equal(describeNews(items.filter((item) => item.kind === 'reviewRequested'))?.severity, 'info')
  assert.equal(describeNews([]), undefined)
})

test('the notify settings default to off with every event, and unknown events are dropped', () => {
  const defaults = normalizeSettings({})
  assert.equal(defaults.notifyEnabled, false)
  assert.deepEqual(defaults.notifyEvents, ['reviewRequested', 'checksFailing', 'changesRequested', 'unreadNotification'])
  const custom = normalizeSettings({ notifyEnabled: true, notifyEvents: ['unreadNotification', 'bogus', 'reviewRequested'] })
  assert.equal(custom.notifyEnabled, true)
  assert.deepEqual(custom.notifyEvents, ['reviewRequested', 'unreadNotification'])
  assert.deepEqual(normalizeSettings({ notifyEvents: [] }).notifyEvents, [])
})
