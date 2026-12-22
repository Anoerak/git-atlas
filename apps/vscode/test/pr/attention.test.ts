import assert from 'node:assert/strict'
import { test } from 'node:test'
import { attentionText } from '../../src/core/pr/format/attention-text.ts'
import { summarizeAttention } from '../../src/core/pr/model/attention.ts'
import type { Attention } from '../../src/core/pr/model/attention.ts'
import { groupPullRequests } from '../../src/core/pr/model/grouping.ts'
import type { GithubNotification } from '../../src/core/pr/model/notification.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { makePr, NOW } from './fixtures.ts'

function note(overrides: Partial<GithubNotification> = {}): GithubNotification {
  return {
    id: '1', unread: true, reason: 'mention', updatedAt: NOW.toISOString(), title: 'Thread', subjectType: 'Issue',
    repo: 'lumen-labs/harbor-api', webUrl: 'https://example.ghe.com/lumen-labs/harbor-api/issues/9', number: 9, ...overrides,
  }
}

const sections = (mine: PullRequest[], review: PullRequest[] = []) => groupPullRequests({ mine, review }, { staleDays: 30, ignoreBots: false, now: NOW })

test('nothing waiting means a total of 0', () => {
  assert.deepEqual(summarizeAttention(sections([makePr()]), []), { total: 0, reviewRequests: 0, needsAttention: 0, otherUnread: 0 })
  assert.deepEqual(summarizeAttention(undefined, []), { total: 0, reviewRequests: 0, needsAttention: 0, otherUnread: 0 })
})

test('review requests and my pull requests that need attention each count once', () => {
  const result = summarizeAttention(
    sections(
      [makePr({ number: 1, checks: 'failure' }), makePr({ number: 2, review: 'changesRequested' }), makePr({ number: 3, mergeable: 'conflicting' }), makePr({ number: 4, checks: 'success', review: 'approved' })],
      [makePr({ number: 10, repo: 'lumen-labs/copper-ui' }), makePr({ number: 11, repo: 'lumen-labs/copper-ui' })],
    ),
    [],
  )
  assert.deepEqual(result, { total: 5, reviewRequests: 2, needsAttention: 3, otherUnread: 0 })
})

test('drafts and pull requests nobody has touched for a long time do not count', () => {
  const stale = makePr({ number: 2, checks: 'failure', updatedAt: new Date(NOW.getTime() - 60 * 86_400_000).toISOString() })
  assert.equal(summarizeAttention(sections([makePr({ number: 1, checks: 'failure', isDraft: true }), stale]), []).total, 0)
})

test('a notification about a pull request already counted is not counted again', () => {
  const result = summarizeAttention(
    sections([makePr({ number: 1, repo: 'lumen-labs/harbor-api', checks: 'failure' })], [makePr({ number: 10, repo: 'lumen-labs/copper-ui' })]),
    [
      note({ id: 'a', subjectType: 'PullRequest', repo: 'lumen-labs/copper-ui', number: 10, reason: 'review_requested' }),
      note({ id: 'b', subjectType: 'PullRequest', repo: 'lumen-labs/harbor-api', number: 1, reason: 'comment' }),
    ],
  )
  assert.deepEqual(result, { total: 2, reviewRequests: 1, needsAttention: 1, otherUnread: 0 })
})

test('other unread notifications are added, read ones and ones in another repository are not mistaken for a match', () => {
  const result = summarizeAttention(sections([makePr({ number: 5, repo: 'lumen-labs/harbor-api', checks: 'failure' })]), [
    note({ id: 'a', subjectType: 'PullRequest', repo: 'lumen-labs/pixel-forge', number: 5 }),
    note({ id: 'b', number: 9, unread: false }),
    note({ id: 'c', subjectType: 'CheckSuite', number: undefined }),
    note({ id: 'd', subjectType: 'Issue', number: 9 }),
  ])
  assert.deepEqual(result, { total: 4, reviewRequests: 0, needsAttention: 1, otherUnread: 3 })
})

test('only notifications are counted while the pull requests are still loading', () => {
  assert.deepEqual(summarizeAttention(undefined, [note({ id: 'a' }), note({ id: 'b', number: 10 })]), { total: 2, reviewRequests: 0, needsAttention: 0, otherUnread: 2 })
})

test('the tooltip spells out where the number comes from', () => {
  const text = (change: Partial<Attention>): string | undefined => attentionText({ total: 0, reviewRequests: 0, needsAttention: 0, otherUnread: 0, ...change })
  assert.equal(text({}), undefined)
  assert.equal(text({ total: 1, reviewRequests: 1 }), '1 needs you: 1 waiting for your review')
  assert.equal(text({ total: 3, reviewRequests: 2, needsAttention: 1 }), '3 need you: 2 waiting for your review, 1 of your pull requests needs attention')
  assert.equal(text({ total: 3, needsAttention: 2, otherUnread: 1 }), '3 need you: 2 of your pull requests need attention, 1 other unread notification')
  assert.equal(text({ total: 2, otherUnread: 2 }), '2 need you: 2 unread notifications')
  assert.equal(text({ total: 1, otherUnread: 1 }), '1 needs you: 1 unread notification')
})
