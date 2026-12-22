import assert from 'node:assert/strict'
import { test } from 'node:test'
import { checksText, reviewText } from '../../src/core/pr/format/pr-view-text.ts'
import { filterSections, groupPullRequests } from '../../src/core/pr/model/grouping.ts'
import { DEFAULT_PR_VIEW, describePrView, isPrFiltering, matchesPrView, needsAttention, normalizePrView } from '../../src/core/pr/model/pr-view.ts'
import type { PrView } from '../../src/core/pr/model/pr-view.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { makePr, NOW } from './fixtures.ts'

const view = (change: Partial<PrView>): PrView => ({ ...DEFAULT_PR_VIEW, ...change })
const numbers = (prs: readonly PullRequest[]): number[] => prs.map((pr) => pr.number)

const prs = [
  makePr({ number: 1, repo: 'lumen-labs/harbor-api', checks: 'failure', review: 'none', author: 'mira-k' }),
  makePr({ number: 2, repo: 'lumen-labs/harbor-api', checks: 'success', review: 'approved', author: 'mira-k' }),
  makePr({ number: 3, repo: 'lumen-labs/copper-ui', checks: 'pending', review: 'changesRequested', author: 'devon-t' }),
  makePr({ number: 4, repo: 'lumen-labs/copper-ui', checks: 'success', review: 'required', author: 'devon-t', mergeable: 'conflicting' }),
  makePr({ number: 5, repo: 'lumen-labs/pixel-forge', checks: 'none', review: 'none', author: 'mira-k' }),
]
const kept = (change: Partial<PrView>): number[] => numbers(prs.filter((pr) => matchesPrView(pr, view(change))))

test('needs attention means failing checks, requested changes or a merge conflict', () => {
  assert.deepEqual(numbers(prs.filter(needsAttention)), [1, 3, 4])
})

test('filters: any value within a kind, all kinds together', () => {
  assert.deepEqual(kept({}), [1, 2, 3, 4, 5])
  assert.deepEqual(kept({ attentionOnly: true }), [1, 3, 4])
  assert.deepEqual(kept({ checks: ['failure', 'pending'] }), [1, 3])
  assert.deepEqual(kept({ reviews: ['approved', 'required'] }), [2, 4])
  assert.deepEqual(kept({ repos: ['lumen-labs/copper-ui'] }), [3, 4])
  assert.deepEqual(kept({ authors: ['mira-k'] }), [1, 2, 5])
  assert.deepEqual(kept({ repos: ['lumen-labs/harbor-api'], checks: ['success'], authors: ['mira-k'] }), [2])
  assert.deepEqual(kept({ attentionOnly: true, checks: ['success'] }), [4])
  assert.deepEqual(kept({ authors: ['nobody'] }), [])
})

test('saved view state is read defensively', () => {
  assert.deepEqual(normalizePrView(undefined), DEFAULT_PR_VIEW)
  assert.deepEqual(normalizePrView('junk'), DEFAULT_PR_VIEW)
  assert.deepEqual(
    normalizePrView({ attentionOnly: 'yes', checks: ['failure', 'exploded', 4, 'failure'], reviews: ['approved', ''], repos: ['a/b', 'a/b'], authors: 'mira-k' }),
    view({ checks: ['failure'], reviews: ['approved'], repos: ['a/b'] }),
  )
  assert.equal(normalizePrView({ attentionOnly: true }).attentionOnly, true)
})

test('isPrFiltering sees every kind of filter', () => {
  assert.equal(isPrFiltering(DEFAULT_PR_VIEW), false)
  for (const change of [{ attentionOnly: true }, { checks: ['none'] }, { reviews: ['none'] }, { repos: ['a/b'] }, { authors: ['x'] }]) {
    assert.equal(isPrFiltering(view(change)), true)
  }
})

test('the header describes the active filters and nothing else', () => {
  assert.equal(describePrView(DEFAULT_PR_VIEW), undefined)
  assert.equal(describePrView(view({ attentionOnly: true })), 'Needs attention')
  assert.equal(describePrView(view({ attentionOnly: true, checks: ['failure'] })), 'Needs attention · checks failing')
  assert.equal(describePrView(view({ reviews: ['approved', 'changesRequested'] })), 'approved, changes requested')
  assert.equal(describePrView(view({ checks: ['failure', 'pending', 'none'], repos: ['lumen-labs/copper-ui'], authors: ['mira-k', 'devon-t', 'li-w'] })), '3 check states · copper-ui · 3 authors')
})

test('texts for checks and reviews', () => {
  assert.equal(checksText('pending'), 'checks running')
  assert.equal(checksText('weird'), 'weird')
  assert.equal(reviewText('required'), 'review required')
  assert.equal(reviewText('none'), 'no review yet')
})

test('filtering sections keeps the sections, drops empty repositories and leaves the input alone', () => {
  const sections = groupPullRequests({ mine: prs, review: [] }, { staleDays: 30, ignoreBots: false, now: NOW })
  const filtered = filterSections(sections, (pr) => pr.repo === 'lumen-labs/copper-ui')
  assert.deepEqual(numbers(filtered.mine.prs).sort(), [3, 4])
  assert.deepEqual(filtered.mine.repos.map((group) => group.repo), ['lumen-labs/copper-ui'])
  assert.deepEqual(filtered.review.prs, [])
  assert.deepEqual(Object.keys(filtered), Object.keys(sections))
  assert.equal(sections.mine.prs.length, 5)
})
