import assert from 'node:assert/strict'
import { test } from 'node:test'
import { mapSearchNode } from '../../src/core/pr/github/pull-request-mapper.ts'

const counts = (entries: Record<string, number>) => Object.entries(entries).map(([state, count]) => ({ state, count }))

function node(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    __typename: 'PullRequest',
    number: 333,
    title: 'Add opt-in sync',
    url: 'https://tenant.ghe.com/acme/harbor-api/pull/333',
    isDraft: false,
    createdAt: '2026-11-16T18:34:04Z',
    updatedAt: '2026-11-17T16:12:16Z',
    reviewDecision: null,
    headRefName: 'feature/sync',
    mergeable: 'MERGEABLE',
    isCrossRepository: false,
    author: { __typename: 'User', login: 'sam' },
    labels: { nodes: [{ name: 'bug' }, { name: 'ui' }] },
    repository: { nameWithOwner: 'acme/harbor-api' },
    reviewRequests: { totalCount: 0 },
    commits: {
      nodes: [
        {
          commit: {
            statusCheckRollup: {
              state: 'SUCCESS',
              contexts: {
                checkRunCountsByState: counts({ SUCCESS: 15, FAILURE: 0, IN_PROGRESS: 0 }),
                statusContextCountsByState: counts({ SUCCESS: 0, PENDING: 0 }),
              },
            },
          },
        },
      ],
    },
    ...overrides,
  }
}

test('maps a complete pull request node', () => {
  assert.deepEqual(mapSearchNode(node()), {
    number: 333,
    title: 'Add opt-in sync',
    url: 'https://tenant.ghe.com/acme/harbor-api/pull/333',
    repo: 'acme/harbor-api',
    isDraft: false,
    createdAt: '2026-11-16T18:34:04Z',
    updatedAt: '2026-11-17T16:12:16Z',
    author: 'sam',
    authorIsBot: false,
    branch: 'feature/sync',
    isCrossRepository: false,
    labels: ['bug', 'ui'],
    mergeable: 'mergeable',
    checks: 'success',
    checkCounts: { passed: 15, failed: 0, pending: 0 },
    review: 'none',
    hasPendingReviewRequests: false,
  })
})

const rollupCases: [string | null, string][] = [
  ['SUCCESS', 'success'],
  ['FAILURE', 'failure'],
  ['ERROR', 'failure'],
  ['PENDING', 'pending'],
  ['EXPECTED', 'pending'],
  [null, 'none'],
]

for (const [state, expected] of rollupCases) {
  test(`rollup ${state} maps to checks ${expected}`, () => {
    const commits = { nodes: [{ commit: { statusCheckRollup: state === null ? null : { state } } }] }
    assert.equal(mapSearchNode(node({ commits }))?.checks, expected)
  })
}

test('a pull request without commits has no checks', () => {
  assert.equal(mapSearchNode(node({ commits: { nodes: [] } }))?.checks, 'none')
})

const reviewCases: [string | null, string][] = [
  ['APPROVED', 'approved'],
  ['CHANGES_REQUESTED', 'changesRequested'],
  ['REVIEW_REQUIRED', 'required'],
  [null, 'none'],
]

for (const [decision, expected] of reviewCases) {
  test(`review decision ${decision} maps to ${expected}`, () => {
    assert.equal(mapSearchNode(node({ reviewDecision: decision }))?.review, expected)
  })
}

test('check run states are folded into passed, failed and pending', () => {
  const contexts = {
    checkRunCountsByState: counts({ SUCCESS: 3, SKIPPED: 1, FAILURE: 1, TIMED_OUT: 1, CANCELLED: 1, QUEUED: 2, IN_PROGRESS: 1 }),
    statusContextCountsByState: counts({ ERROR: 1, PENDING: 1, EXPECTED: 1, SUCCESS: 2 }),
  }
  const commits = { nodes: [{ commit: { statusCheckRollup: { state: 'FAILURE', contexts } } }] }
  assert.deepEqual(mapSearchNode(node({ commits }))?.checkCounts, { passed: 6, failed: 4, pending: 5 })
})

test('pending review requests and conflicts are detected', () => {
  const pr = mapSearchNode(node({ reviewRequests: { totalCount: 2 }, mergeable: 'CONFLICTING' }))
  assert.equal(pr?.hasPendingReviewRequests, true)
  assert.equal(pr?.mergeable, 'conflicting')
  assert.equal(mapSearchNode(node({ mergeable: 'UNKNOWN' }))?.mergeable, 'unknown')
})

test('bot and deleted authors are recognised', () => {
  assert.equal(mapSearchNode(node({ author: { __typename: 'Bot', login: 'dependabot' } }))?.authorIsBot, true)
  const ghost = mapSearchNode(node({ author: null }))
  assert.equal(ghost?.author, 'ghost')
  assert.equal(ghost?.authorIsBot, false)
})

test('nodes that are not usable pull requests are skipped', () => {
  assert.equal(mapSearchNode(node({ __typename: 'Issue' })), undefined)
  assert.equal(mapSearchNode(node({ url: undefined })), undefined)
  assert.equal(mapSearchNode(node({ repository: null })), undefined)
  assert.equal(mapSearchNode(null), undefined)
  assert.equal(mapSearchNode('text'), undefined)
})
