import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { PullComment, PullConversation, PullReview, ReviewThread } from '../../src/core/pr/model/pull-conversation.ts'
import type { PullDetail } from '../../src/core/pr/model/pull-detail.ts'
import { buildTimeline, roleOf, threadsByPath } from '../../src/core/pr/view/pull-timeline.ts'
import { statusRows } from '../../src/core/pr/view/pull-status.ts'

const comment = (id: string, createdAt: string, author = 'devon'): PullComment => ({ id, author, avatarUrl: '', association: '', createdAt, html: '', url: '', diffHunk: '', reviewId: '' })
const review = (id: string, submittedAt: string): PullReview => ({ id, author: 'priya', avatarUrl: '', verdict: 'commented', submittedAt, html: '', url: '' })
const thread = (id: string, path: string, at: string, reviewId = ''): ReviewThread => ({ id, path, line: 3, isResolved: false, isOutdated: false, comments: [{ ...comment(`${id}-c`, at), reviewId }] })

function conversation(over: Partial<PullConversation> = {}): PullConversation {
  return {
    repo: 'a/b', number: 1, title: 't', url: '', state: 'open', isDraft: false, author: 'mira', avatarUrl: '', createdAt: '', mergedAt: undefined, closedAt: undefined,
    mergedBy: undefined, branch: 'f', base: 'main', commitCount: 1, commitHashes: [], descriptionHtml: '', labels: [], assignees: [], mergeStatus: 'UNKNOWN', comments: [], commentCount: 0,
    reviews: [], reviewCount: 0, threads: [], threadCount: 0, ...over,
  }
}

test('comments, reviews and threads come in the order they happened', () => {
  const { entries, hidden } = buildTimeline(
    conversation({
      comments: [comment('c1', '2026-12-22T09:00:00Z'), comment('c2', '2026-12-22T11:00:00Z')],
      commentCount: 2,
      reviews: [review('r1', '2026-12-22T10:00:00Z')],
      reviewCount: 1,
      threads: [thread('t1', 'a.ts', '2026-12-22T10:00:00Z')],
      threadCount: 1,
    }),
  )
  assert.deepEqual(entries.map((entry) => entry.kind), ['comment', 'review', 'thread', 'comment'])
  assert.equal(hidden, 0)
})

test('the threads of a review come under it even when their comments are older than the review', () => {
  const { entries } = buildTimeline(
    conversation({
      reviews: [review('r1', '2026-12-22T10:00:00Z')],
      reviewCount: 1,
      threads: [thread('t1', 'a.ts', '2026-12-22T09:50:00Z', 'r1'), thread('t2', 'b.ts', '2026-12-22T09:55:00Z', 'r1'), thread('t3', 'c.ts', '2026-12-22T09:30:00Z', 'gone')],
      threadCount: 3,
    }),
  )
  assert.deepEqual(entries.map((entry) => entry.kind), ['thread', 'review'])
  const owner = entries[1]!
  assert.equal(owner.kind === 'review' && owner.threads.map((item) => item.id).join(), 't1,t2')
  assert.equal(entries[0]!.kind === 'thread' && entries[0]!.thread.id, 't3')
})

test('what GitHub has beyond the first page is counted, never negative', () => {
  const { hidden } = buildTimeline(conversation({ comments: [comment('c1', '2026-12-22T09:00:00Z')], commentCount: 60, reviewCount: 2, threadCount: 0 }))
  assert.equal(hidden, 59 + 2)
  assert.equal(buildTimeline(conversation({ commentCount: 0, comments: [comment('c', '')] })).hidden, 0)
})

test('the author of the pull request is marked as such, other people keep the role GitHub gives', () => {
  assert.equal(roleOf('mira', 'Member', 'mira'), 'Author')
  assert.equal(roleOf('devon', 'Member', 'mira'), 'Member')
  assert.equal(roleOf('devon', '', 'mira'), '')
})

test('threads are grouped by the file they are about', () => {
  const byPath = threadsByPath([thread('t1', 'a.ts', ''), thread('t2', 'b.ts', ''), thread('t3', 'a.ts', '')])
  assert.deepEqual([...byPath].map(([path, list]) => [path, list.map((item) => item.id)]), [['a.ts', ['t1', 't3']], ['b.ts', ['t2']]])
})

function detail(over: Partial<PullDetail> = {}): PullDetail {
  return {
    repo: 'a/b', number: 1, title: 't', url: '', state: 'open', isDraft: false, author: 'mira', createdAt: '', updatedAt: '', branch: 'f', base: 'main', additions: 0, deletions: 0,
    changedFiles: 0, review: 'none', mergeable: 'mergeable', reviewers: [], checks: [], files: [], ...over,
  }
}
const check = (status: 'passed' | 'failed' | 'running' | 'queued') => ({ name: status, status, startedAt: undefined, completedAt: undefined, url: undefined })
const ago = (iso: string) => `ago(${iso})`

test('the strip says what stands in the way: checks, review and conflicts', () => {
  const rows = statusRows(
    detail({
      review: 'required',
      mergeable: 'conflicting',
      checks: [check('passed'), check('passed'), check('running'), check('running'), check('queued')],
      reviewers: [{ login: 'p', label: 'Priya N.', state: 'requested' }, { login: 'd', label: 'Devon T.', state: 'requested' }],
    }),
    undefined,
    ago,
  )
  assert.deepEqual(rows.map((row) => [row.id, row.tone, row.title, row.sub, row.action]), [
    ['checks', 'wait', 'Checks running', '3 of 5 running, 2 passed', undefined],
    ['review', 'wait', 'Review required', 'Waiting for Priya N. and Devon T.', undefined],
    ['merge', 'bad', 'Conflicts with main', 'They must be resolved before it can merge.', 'preview-merge'],
  ])
})

test('a failed check wins over a running one, and all passed says so', () => {
  assert.deepEqual(statusRows(detail({ checks: [check('failed'), check('running'), check('passed')] }), undefined, ago)[0], {
    id: 'checks', tone: 'bad', title: 'Checks failed', sub: '1 of 3 failed, 1 still running, 1 passed',
  })
  assert.deepEqual(statusRows(detail({ checks: [check('passed')] }), undefined, ago)[0], { id: 'checks', tone: 'ok', title: 'All checks passed', sub: '1 successful check' })
})

test('an approved pull request names who approved it, one that needs changes names who asked', () => {
  const people = [{ login: 'd', label: 'Devon T.', state: 'approved' as const }, { login: 'p', label: 'Priya N.', state: 'changesRequested' as const }]
  assert.deepEqual(statusRows(detail({ review: 'approved', reviewers: people }), undefined, ago).find((row) => row.id === 'review'), { id: 'review', tone: 'ok', title: 'Approved', sub: 'by Devon T.' })
  assert.equal(statusRows(detail({ review: 'changesRequested', reviewers: people }), undefined, ago).find((row) => row.id === 'review')!.sub, 'by Priya N.')
})

test('a draft, a branch that is behind and a blocked merge each say so', () => {
  assert.equal(statusRows(detail({ isDraft: true }), undefined, ago).at(-1)!.title, 'Draft')
  assert.equal(statusRows(detail({ mergeable: 'unknown' }), conversation({ mergeStatus: 'BEHIND' }), ago).at(-1)!.title, 'Out of date with main')
  assert.equal(statusRows(detail({ mergeable: 'unknown' }), conversation({ mergeStatus: 'BLOCKED' }), ago).at(-1)!.title, 'Merging is blocked')
  assert.deepEqual(statusRows(detail({ mergeable: 'unknown' }), conversation({ mergeStatus: 'UNKNOWN' }), ago), [])
})

test('a merged or closed pull request has just its outcome', () => {
  const merged = statusRows(detail({ state: 'merged', checks: [check('failed')] }), conversation({ mergedBy: 'devon', mergedAt: '2026-12-22T11:00:00Z' }), ago)
  assert.deepEqual(merged, [{ id: 'merge', tone: 'ok', title: 'Merged', sub: 'by devon ago(2026-12-22T11:00:00Z)' }])
  assert.deepEqual(statusRows(detail({ state: 'closed' }), undefined, ago), [{ id: 'merge', tone: 'bad', title: 'Closed without merging', sub: '' }])
})
