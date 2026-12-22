import assert from 'node:assert/strict'
import { test } from 'node:test'
import { formatAge, formatClock } from '../../src/core/pr/format/age.ts'
import { sectionIcon, statusIcon } from '../../src/core/pr/format/icons.ts'
import { prState } from '../../src/core/pr/format/pr-state.ts'
import type { PullRequest } from '../../src/core/pr/model/pull-request.ts'
import { buildRowDescription, buildRowLabel, shouldShowAuthor } from '../../src/core/pr/format/row-label.ts'
import { sectionTitle } from '../../src/core/pr/format/section-title.ts'
import { buildTooltip, describeChecks } from '../../src/core/pr/format/tooltip.ts'
import { daysAgo, hoursAgo, makePr, NOW } from './fixtures.ts'

const minutesAgo = (minutes: number): string => new Date(NOW.getTime() - minutes * 60_000).toISOString()

test('age uses minutes, hours and days', () => {
  assert.equal(formatAge(minutesAgo(0), NOW), '0m')
  assert.equal(formatAge(minutesAgo(21), NOW), '21m')
  assert.equal(formatAge(minutesAgo(59), NOW), '59m')
  assert.equal(formatAge(minutesAgo(60), NOW), '1h')
  assert.equal(formatAge(hoursAgo(23), NOW), '23h')
  assert.equal(formatAge(hoursAgo(24), NOW), '1d')
  assert.equal(formatAge(daysAgo(30), NOW), '30d')
})

test('age never goes negative and tolerates bad input', () => {
  assert.equal(formatAge(minutesAgo(-10), NOW), '0m')
  assert.equal(formatAge('not a date', NOW), '')
})

test('clock is zero padded HH:MM', () => {
  assert.equal(formatClock(new Date(2026, 10, 18, 9, 5)), '09:05')
  assert.equal(formatClock(new Date(2026, 10, 18, 23, 41)), '23:41')
})

test('the state of a pull request: draft, changes requested, approved, waiting for review, open', () => {
  const state = (change: Partial<PullRequest>) => prState(makePr(change))
  assert.equal(state({ isDraft: true, review: 'approved' }), 'draft')
  assert.equal(state({ review: 'changesRequested', hasPendingReviewRequests: true }), 'changesRequested')
  assert.equal(state({ review: 'approved', hasPendingReviewRequests: true }), 'approved')
  assert.equal(state({ review: 'required' }), 'waiting')
  assert.equal(state({ review: 'none', hasPendingReviewRequests: true }), 'waiting')
  assert.equal(state({ review: 'none' }), 'open')
})

test('the icon follows the state and ignores the checks', () => {
  const icon = (change: Partial<PullRequest>) => statusIcon(makePr(change))
  assert.deepEqual(icon({ isDraft: true }), { id: 'git-pull-request-draft', color: 'descriptionForeground' })
  assert.deepEqual(icon({ review: 'required' }), { id: 'clock', color: 'charts.yellow' })
  assert.deepEqual(icon({ review: 'changesRequested' }), { id: 'request-changes', color: 'charts.orange' })
  assert.deepEqual(icon({ review: 'approved' }), { id: 'check-all', color: 'charts.green' })
  assert.deepEqual(icon({ review: 'none' }), { id: 'git-pull-request' })
  for (const checks of ['failure', 'pending', 'success', 'none'] as const) {
    assert.deepEqual(icon({ review: 'required', checks }), { id: 'clock', color: 'charts.yellow' })
  }
})

test('a section with something in it keeps the normal colour, an empty one fades', () => {
  assert.deepEqual(sectionIcon('review', 3), { id: 'eye' })
  assert.deepEqual(sectionIcon('old', 0), { id: 'history', color: 'disabledForeground' })
  assert.deepEqual(['mine', 'review', 'waiting', 'drafts', 'old'].map((id) => sectionIcon(id as 'mine', 1).id), ['git-pull-request', 'eye', 'watch', 'git-pull-request-draft', 'history'])
})

test('the row label is the number and the title', () => {
  const pr = makePr({ number: 1072, title: 'Add opt-in local network configuration sync' })
  assert.equal(buildRowLabel(pr), '#1072 Add opt-in local network configuration sync')
})

test('the row description shows the author only when asked, then the age', () => {
  const pr = makePr({ author: 'mira-k', updatedAt: minutesAgo(21), review: 'none' })
  assert.equal(buildRowDescription(pr, true, NOW), 'mira-k · 21m')
  assert.equal(buildRowDescription(pr, false, NOW), '21m')
})

test('the row description starts with failing or running checks and conflicts, passing is silent', () => {
  const at = minutesAgo(90)
  assert.equal(buildRowDescription(makePr({ checks: 'failure', updatedAt: at }), false, NOW), 'checks failing · 1h')
  assert.equal(buildRowDescription(makePr({ checks: 'pending', author: 'devon-t', updatedAt: at }), true, NOW), 'checks running · devon-t · 1h')
  assert.equal(buildRowDescription(makePr({ checks: 'failure', mergeable: 'conflicting', updatedAt: at }), false, NOW), 'checks failing · conflicts · 1h')
  assert.equal(buildRowDescription(makePr({ checks: 'success', review: 'approved', updatedAt: at }), false, NOW), '1h')
  assert.equal(buildRowDescription(makePr({ checks: 'none', review: 'changesRequested', updatedAt: at }), false, NOW), '1h')
})

test('showAuthor modes', () => {
  assert.equal(shouldShowAuthor('review', 'review'), true)
  assert.equal(shouldShowAuthor('review', 'mine'), false)
  assert.equal(shouldShowAuthor('always', 'drafts'), true)
  assert.equal(shouldShowAuthor('never', 'review'), false)
})

test('section titles', () => {
  assert.equal(sectionTitle('mine', 30), 'My pull requests')
  assert.equal(sectionTitle('review', 30), 'Waiting for my review')
  assert.equal(sectionTitle('waiting', 30), 'Waiting on others')
  assert.equal(sectionTitle('drafts', 30), 'Drafts')
  assert.equal(sectionTitle('old', 14), 'No updates for 14+ days')
})

test('checks are described with their counts when known', () => {
  const pr = makePr({ checks: 'failure', checkCounts: { passed: 12, failed: 1, pending: 2 } })
  assert.equal(describeChecks(pr), 'failing (12 passed, 1 failed, 2 pending)')
  assert.equal(describeChecks(makePr({ checks: 'none' })), 'none')
  assert.equal(describeChecks(makePr({ checks: 'success', checkCounts: { passed: 0, failed: 0, pending: 0 } })), 'all passing')
})

test('the tooltip lists title, branch, labels, mergeable state, checks and review', () => {
  const tooltip = buildTooltip(
    makePr({
      number: 7,
      title: 'Fix input selection',
      repo: 'acme/copper-ui',
      branch: 'fix/input',
      labels: ['bug', 'ui'],
      mergeable: 'conflicting',
      review: 'changesRequested',
    }),
  )
  assert.match(tooltip, /^#7 Fix input selection/)
  assert.match(tooltip, /acme\/copper-ui · fix\/input · by sam/)
  assert.match(tooltip, /Status: Changes requested/)
  assert.match(tooltip, /Labels: bug, ui/)
  assert.match(tooltip, /Mergeable: has conflicts/)
  assert.match(tooltip, /Checks: all passing/)
  assert.match(tooltip, /Review: changes requested/)
})

test('the tooltip leaves out an empty label line', () => {
  assert.doesNotMatch(buildTooltip(makePr()), /Labels/)
})
