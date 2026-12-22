import assert from 'node:assert/strict'
import { test } from 'node:test'
import { groupPullRequests, summarizeCounts } from '../../src/core/pr/model/grouping.ts'
import type { GroupingOptions } from '../../src/core/pr/model/grouping.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { daysAgo, hoursAgo, makePr, NOW } from './fixtures.ts'

const options: GroupingOptions = { staleDays: 30, ignoreBots: false, now: NOW }
const numbers = (prs: readonly PullRequest[]): number[] => prs.map((pr) => pr.number)

function group(mine: PullRequest[], review: PullRequest[] = [], overrides: Partial<GroupingOptions> = {}) {
  return groupPullRequests({ mine, review }, { ...options, ...overrides })
}

test('authored pull requests are split into mine, drafts and old', () => {
  const sections = group([
    makePr({ number: 1 }),
    makePr({ number: 2, isDraft: true }),
    makePr({ number: 3, updatedAt: daysAgo(45) }),
    makePr({ number: 4, isDraft: true, updatedAt: daysAgo(90) }),
  ])
  assert.deepEqual(numbers(sections.mine.prs), [1])
  assert.deepEqual(numbers(sections.drafts.prs).sort(), [2, 4])
  assert.deepEqual(numbers(sections.old.prs), [3])
})

test('the stale threshold is inclusive on the fresh side', () => {
  const sections = group([makePr({ number: 1, updatedAt: daysAgo(30) }), makePr({ number: 2, updatedAt: hoursAgo(30 * 24 + 1) })])
  assert.deepEqual(numbers(sections.mine.prs), [1])
  assert.deepEqual(numbers(sections.old.prs), [2])
})

test('staleDays is configurable', () => {
  const sections = group([makePr({ number: 1, updatedAt: daysAgo(10) })], [], { staleDays: 7 })
  assert.deepEqual(numbers(sections.old.prs), [1])
})

test('waiting on others is a view of my fresh pull requests with pending reviews', () => {
  const sections = group([
    makePr({ number: 1, hasPendingReviewRequests: true }),
    makePr({ number: 2, review: 'required' }),
    makePr({ number: 3, review: 'approved' }),
    makePr({ number: 4, hasPendingReviewRequests: true, isDraft: true }),
    makePr({ number: 5, hasPendingReviewRequests: true, updatedAt: daysAgo(60) }),
  ])
  assert.deepEqual(numbers(sections.waiting.prs).sort(), [1, 2])
  assert.deepEqual(numbers(sections.mine.prs).sort(), [1, 2, 3])
})

test('review excludes drafts and my own pull requests', () => {
  const own = makePr({ number: 1 })
  const sections = group([own], [own, makePr({ number: 2 }), makePr({ number: 3, isDraft: true })])
  assert.deepEqual(numbers(sections.review.prs), [2])
  assert.deepEqual(numbers(sections.mine.prs), [1])
})

test('ignoreBots hides bot authors in review only', () => {
  const bot = makePr({ number: 2, authorIsBot: true, author: 'dependabot' })
  const human = makePr({ number: 3 })
  assert.deepEqual(numbers(group([], [bot, human], { ignoreBots: true }).review.prs), [3])
  assert.deepEqual(numbers(group([], [bot, human], { ignoreBots: false }).review.prs).sort(), [2, 3])
})

test('duplicates in the input never repeat inside a section', () => {
  const pr = makePr({ number: 1, hasPendingReviewRequests: true })
  const other = makePr({ number: 2 })
  const sections = group([pr, pr], [other, other])
  assert.equal(sections.mine.prs.length, 1)
  assert.equal(sections.waiting.prs.length, 1)
  assert.equal(sections.review.prs.length, 1)
})

test('pull requests sort by update time, newest first', () => {
  const sections = group([
    makePr({ number: 1, updatedAt: hoursAgo(10) }),
    makePr({ number: 2, updatedAt: hoursAgo(1) }),
    makePr({ number: 3, updatedAt: hoursAgo(5) }),
  ])
  assert.deepEqual(numbers(sections.mine.prs), [2, 3, 1])
})

test('repos are grouped alphabetically with their newest pull request first', () => {
  const sections = group([
    makePr({ number: 1, repo: 'acme/quill-docs', updatedAt: hoursAgo(5) }),
    makePr({ number: 2, repo: 'acme/copper-ui', updatedAt: hoursAgo(9) }),
    makePr({ number: 3, repo: 'acme/copper-ui', updatedAt: hoursAgo(2) }),
    makePr({ number: 4, repo: 'acme/meadow-cli' }),
  ])
  assert.deepEqual(
    sections.mine.repos.map((repo) => repo.label),
    ['copper-ui', 'meadow-cli', 'quill-docs'],
  )
  assert.deepEqual(numbers(sections.mine.repos[0]?.prs ?? []), [3, 2])
})

test('repos that share a short name keep their owner', () => {
  const sections = group([
    makePr({ number: 1, repo: 'acme/quill-docs' }),
    makePr({ number: 2, repo: 'other/quill-docs' }),
    makePr({ number: 3, repo: 'acme/app' }),
  ])
  assert.deepEqual(
    sections.mine.repos.map((repo) => repo.label),
    ['acme/quill-docs', 'app', 'other/quill-docs'],
  )
})

test('summarizeCounts reports mine, failing checks and review', () => {
  const sections = group(
    [makePr({ number: 1, checks: 'failure' }), makePr({ number: 2 }), makePr({ number: 3, isDraft: true, checks: 'failure' })],
    [makePr({ number: 4 }), makePr({ number: 5 })],
  )
  assert.deepEqual(summarizeCounts(sections), { mine: 2, failing: 1, review: 2 })
})

test('empty input gives empty sections', () => {
  const sections = group([])
  assert.equal(sections.mine.prs.length, 0)
  assert.deepEqual(sections.review.repos, [])
})
