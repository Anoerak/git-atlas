import assert from 'node:assert/strict'
import { test } from 'node:test'
import type { GraphqlClient } from '../../src/core/pr/github/graphql-client.ts'
import { fetchFilePatches, fetchPullDetail, mapFilePatch } from '../../src/core/pr/github/fetch-pull-detail.ts'
import { mapPullConversation, mapPullDetail } from '../../src/core/pr/github/pull-detail-mapper.ts'
import type { RestClient } from '../../src/core/pr/github/rest-client.ts'
import { checkDuration, tallyChecks } from '../../src/core/pr/model/pull-detail.ts'
import type { CheckItem } from '../../src/core/pr/model/pull-detail.ts'

// The shape GitHub sends, with invented names. Two things came from a real pull request: a reviewer that is null, and a skipped check stamped as finished before it started.
const detailNode = {
  number: 421,
  title: 'Add sliding-window rate limiter',
  url: 'https://github.com/lumen-labs/harbor-api/pull/421',
  state: 'OPEN',
  isDraft: false,
  createdAt: '2026-12-22T08:00:00Z',
  updatedAt: '2026-12-22T10:00:00Z',
  headRefName: 'feature/rate-limiter',
  baseRefName: 'main',
  additions: 723,
  deletions: 5,
  changedFiles: 12,
  reviewDecision: 'REVIEW_REQUIRED',
  mergeable: 'CONFLICTING',
  author: { login: 'mira' },
  files: {
    nodes: [
      { path: 'src/limiter.ts', additions: 6, deletions: 1, changeType: 'MODIFIED' },
      { path: 'test/headers.test.ts', additions: 58, deletions: 0, changeType: 'ADDED' },
      { path: 'docs/old.md', additions: 0, deletions: 9, changeType: 'DELETED' },
      { path: 'docs/new.md', additions: 3, deletions: 3, changeType: 'RENAMED' },
    ],
    pageInfo: { hasNextPage: false, endCursor: 'MQ' },
  },
  reviewRequests: {
    nodes: [
      { requestedReviewer: { __typename: 'User', login: 'priya', name: 'Priya N.' } },
      { requestedReviewer: null },
      { requestedReviewer: { __typename: 'Team', name: 'platform' } },
    ],
  },
  latestReviews: { nodes: [{ state: 'APPROVED', author: { login: 'devon' } }, { state: 'COMMENTED', author: { login: 'priya' } }, { state: 'PENDING', author: { login: 'tomas' } }] },
  commits: {
    nodes: [
      {
        commit: {
          statusCheckRollup: {
            contexts: {
              nodes: [
                { __typename: 'CheckRun', name: 'build', status: 'COMPLETED', conclusion: 'SUCCESS', startedAt: '2026-12-22T09:00:00Z', completedAt: '2026-12-22T09:01:12Z', detailsUrl: 'https://github.com/x/y/actions/runs/1' },
                { __typename: 'CheckRun', name: 'label', status: 'COMPLETED', conclusion: 'SKIPPED', startedAt: '2026-12-22T09:00:05Z', completedAt: '2026-12-22T09:00:00Z' },
                { __typename: 'CheckRun', name: 'lint', status: 'COMPLETED', conclusion: 'FAILURE', startedAt: '2026-12-22T09:00:00Z', completedAt: '2026-12-22T09:00:30Z' },
                { __typename: 'CheckRun', name: 'e2e', status: 'IN_PROGRESS', startedAt: '2026-12-22T09:30:00Z' },
                { __typename: 'CheckRun', name: 'deploy', status: 'QUEUED' },
                { __typename: 'StatusContext', context: 'ci/legacy', state: 'SUCCESS', createdAt: '2026-12-22T09:00:00Z', targetUrl: 'https://ci.example.com/1' },
                { __typename: 'StatusContext', context: 'ci/slow', state: 'PENDING', createdAt: '2026-12-22T09:00:00Z' },
                { __typename: 'Unknown' },
              ],
            },
          },
        },
      },
    ],
  },
}

test('the details read state, branches, review, merge state and the line totals', () => {
  const detail = mapPullDetail(detailNode, 'lumen-labs/harbor-api')!
  assert.deepEqual(
    [detail.state, detail.branch, detail.base, detail.review, detail.mergeable, detail.additions, detail.deletions, detail.changedFiles, detail.author],
    ['open', 'feature/rate-limiter', 'main', 'required', 'conflicting', 723, 5, 12, 'mira'],
  )
  assert.deepEqual(detail.files.map((file) => [file.path, file.status]), [['src/limiter.ts', 'M'], ['test/headers.test.ts', 'A'], ['docs/old.md', 'D'], ['docs/new.md', 'R']])
})

test('a check keeps its own status, whether it is a check run or an old style status', () => {
  const checks = mapPullDetail(detailNode, 'a/b')!.checks
  assert.deepEqual(checks.map((check) => [check.name, check.status]), [
    ['build', 'passed'],
    ['label', 'passed'],
    ['lint', 'failed'],
    ['e2e', 'running'],
    ['deploy', 'queued'],
    ['ci/legacy', 'passed'],
    ['ci/slow', 'running'],
  ])
  assert.equal(checks[0]!.url, 'https://github.com/x/y/actions/runs/1')
  assert.deepEqual(tallyChecks(checks), { passed: 3, failed: 1, running: 2, queued: 1 })
})

test('people asked to review come first, a reviewer GitHub hides is skipped and a pending review is not shown', () => {
  const reviewers = mapPullDetail(detailNode, 'a/b')!.reviewers
  assert.deepEqual(reviewers.map((who) => [who.login, who.label, who.state]), [
    ['priya', 'Priya N.', 'requested'],
    ['platform', 'platform', 'requested'],
    ['devon', 'devon', 'approved'],
  ])
})

test('a duration is the finished time, the time so far for a running check, and never negative', () => {
  const now = Date.parse('2026-12-22T09:30:42Z')
  const check = (patch: Partial<CheckItem>): CheckItem => ({ name: 'x', status: 'passed', startedAt: undefined, completedAt: undefined, url: undefined, ...patch })
  assert.equal(checkDuration(check({ startedAt: '2026-12-22T09:00:00Z', completedAt: '2026-12-22T09:01:12Z' }), now), '1m 12s')
  assert.equal(checkDuration(check({ startedAt: '2026-12-22T09:00:00Z', completedAt: '2026-12-22T09:00:30Z' }), now), '30s')
  assert.equal(checkDuration(check({ status: 'running', startedAt: '2026-12-22T09:30:00Z' }), now), '42s')
  assert.equal(checkDuration(check({ startedAt: '2026-12-22T09:00:05Z', completedAt: '2026-12-22T09:00:00Z' }), now), '0s')
  assert.equal(checkDuration(check({ status: 'queued' }), now), undefined)
  assert.equal(checkDuration(check({ startedAt: '2026-12-22T09:00:00Z' }), now), undefined)
})

const conversationNode = {
  number: 421,
  title: 'Add sliding-window rate limiter',
  url: 'https://github.com/lumen-labs/harbor-api/pull/421',
  state: 'MERGED',
  isDraft: false,
  createdAt: '2026-12-22T08:00:00Z',
  mergedAt: '2026-12-22T11:00:00Z',
  closedAt: '2026-12-22T11:00:00Z',
  headRefName: 'feature/rate-limiter',
  baseRefName: 'main',
  mergeStateStatus: 'CLEAN',
  bodyHTML: '<p>Adds the limiter.</p>',
  author: { login: 'mira', avatarUrl: 'https://avatars.example.com/u/1' },
  mergedBy: { login: 'devon' },
  commitCount: { totalCount: 6 },
  firstCommits: { nodes: [{ commit: { abbreviatedOid: '5d08b92' } }, { commit: null }, { commit: { abbreviatedOid: '3f9a2c1' } }] },
  labels: { nodes: [{ name: 'backend', color: '0e8a16' }, { name: 'odd', color: 'red; background:url(x)' }, { color: '000000' }] },
  assignees: { nodes: [{ login: 'mira' }] },
  comments: {
    totalCount: 3,
    nodes: [
      { id: 'c1', bodyHTML: '<p>Rebase?</p>', createdAt: '2026-12-22T09:00:00Z', url: 'https://x/c1', authorAssociation: 'MEMBER', author: { login: 'devon', avatarUrl: 'https://avatars.example.com/u/2' } },
      { id: 'c2', bodyHTML: '', createdAt: '2026-12-22T09:10:00Z', url: '', authorAssociation: 'FIRST_TIME_CONTRIBUTOR', author: null },
    ],
  },
  reviews: { totalCount: 1, nodes: [{ id: 'r1', state: 'CHANGES_REQUESTED', bodyHTML: '', submittedAt: '2026-12-22T09:20:00Z', url: '', author: { login: 'priya', avatarUrl: '' } }] },
  reviewThreads: {
    totalCount: 2,
    nodes: [
      { id: 't1', isResolved: false, isOutdated: false, path: 'src/limiter.ts', line: 42, comments: { nodes: [{ id: 'tc1', bodyHTML: '<p>Use ceil.</p>', createdAt: '2026-12-22T09:21:00Z', url: '', diffHunk: '@@ -1 +1 @@\n-a\n+b', authorAssociation: 'NONE', pullRequestReview: { id: 'r1' }, author: { login: 'priya', avatarUrl: '' } }] } },
      { id: 't2', isResolved: true, isOutdated: true, path: 'src/old.ts', line: null, comments: { nodes: [] } },
    ],
  },
}

test('the conversation keeps the merge facts, the counts GitHub reports and the labels it can show', () => {
  const page = mapPullConversation(conversationNode, 'lumen-labs/harbor-api')!
  assert.deepEqual([page.state, page.mergedBy, page.commitCount, page.mergeStatus, page.commentCount, page.reviewCount, page.threadCount], ['merged', 'devon', 6, 'CLEAN', 3, 1, 2])
  assert.deepEqual(page.labels, [{ name: 'backend', color: '0e8a16' }, { name: 'odd', color: '' }])
  assert.deepEqual(page.assignees, ['mira'])
  assert.deepEqual(page.commitHashes, ['5d08b92', '3f9a2c1'])
})

test('a comment says who wrote it, what role they have, and falls back to ghost for a deleted account', () => {
  const [first, second] = mapPullConversation(conversationNode, 'a/b')!.comments
  assert.deepEqual([first!.author, first!.association], ['devon', 'Member'])
  assert.deepEqual([second!.author, second!.association, second!.html], ['ghost', '', ''])
})

test('a review thread keeps the diff it hangs on and tolerates a line that is gone', () => {
  const [live, outdated] = mapPullConversation(conversationNode, 'a/b')!.threads
  assert.equal(live!.line, 42)
  assert.equal(live!.comments[0]!.reviewId, 'r1')
  assert.equal(live!.comments[0]!.diffHunk, '@@ -1 +1 @@\n-a\n+b')
  assert.deepEqual([outdated!.line, outdated!.isResolved, outdated!.isOutdated, outdated!.comments.length], [undefined, true, true, 0])
  assert.equal(mapPullConversation(conversationNode, 'a/b')!.reviews[0]!.verdict, 'changesRequested')
})

test('nothing comes back for a pull request GitHub did not send', () => {
  assert.equal(mapPullDetail(null, 'a/b'), undefined)
  assert.equal(mapPullConversation({}, 'a/b'), undefined)
})

function graphql(pages: unknown[]): GraphqlClient & { calls: number } {
  const client = {
    calls: 0,
    request: async () => {
      const page = pages[client.calls]
      client.calls += 1
      if (page instanceof Error) throw page
      return { data: page as Record<string, unknown>, warnings: [], samlBlocked: false }
    },
  }
  return client
}

const wrap = (files: unknown) => ({ repository: { pullRequest: files } })

test('a pull request with more than a hundred files is read page by page, and a failed page leaves a shorter list', async () => {
  const first = wrap({ ...detailNode, files: { nodes: [{ path: 'a.ts', additions: 1, deletions: 0, changeType: 'ADDED' }], pageInfo: { hasNextPage: true, endCursor: 'c1' } } })
  const second = wrap({ files: { nodes: [{ path: 'b.ts', additions: 1, deletions: 0, changeType: 'ADDED' }], pageInfo: { hasNextPage: true, endCursor: 'c2' } } })
  const all = await fetchPullDetail(graphql([first, second, wrap({ files: { nodes: [{ path: 'c.ts', additions: 1, deletions: 0, changeType: 'ADDED' }], pageInfo: { hasNextPage: false } } })]), 'a/b', 421)
  assert.deepEqual(all!.files.map((file) => file.path), ['a.ts', 'b.ts', 'c.ts'])

  const broken = await fetchPullDetail(graphql([first, new Error('timeout')]), 'a/b', 421)
  assert.deepEqual(broken!.files.map((file) => file.path), ['a.ts'])
})

test('a repository name that is not owner/name is not sent to GitHub', async () => {
  const client = graphql([])
  assert.equal(await fetchPullDetail(client, 'not-a-repo', 1), undefined)
  assert.equal(await fetchPullDetail(client, 'a/b/c', 1), undefined)
  assert.equal(client.calls, 0)
})

test('the patch of a file is kept, a binary file has none, and a rename remembers its old path', () => {
  assert.deepEqual(mapFilePatch({ filename: 'a.ts', status: 'modified', additions: 2, deletions: 1, patch: '@@ -1 +1 @@\n-a\n+b' }), {
    path: 'a.ts',
    oldPath: undefined,
    status: 'M',
    additions: 2,
    deletions: 1,
    patch: '@@ -1 +1 @@\n-a\n+b',
  })
  assert.equal(mapFilePatch({ filename: 'logo.png', status: 'added', additions: 0, deletions: 0 })!.patch, undefined)
  const renamed = mapFilePatch({ filename: 'new.ts', previous_filename: 'old.ts', status: 'renamed', additions: 0, deletions: 0 })!
  assert.deepEqual([renamed.status, renamed.oldPath], ['R', 'old.ts'])
  assert.equal(mapFilePatch({ status: 'added' }), undefined)
})

test('the patches follow the next links and keep the repository name safe in the address', async () => {
  const urls: string[] = []
  const pages = [
    { body: [{ filename: 'a.ts', status: 'added', patch: '+a' }], next: 'https://api.github.com/page2' },
    { body: [{ filename: 'b.ts', status: 'removed', patch: '-b' }], next: undefined },
  ]
  const client: RestClient = {
    resolve: (path) => `https://api.github.com${path}`,
    get: async (url) => {
      urls.push(url)
      return pages[urls.length - 1]!
    },
    send: async () => undefined,
  }
  const files = await fetchFilePatches(client, 'lumen labs/harbor-api', 421)
  assert.deepEqual(files.map((file) => [file.path, file.status]), [['a.ts', 'A'], ['b.ts', 'D']])
  assert.equal(urls[0], 'https://api.github.com/repos/lumen%20labs/harbor-api/pulls/421/files?per_page=100')
  assert.deepEqual(await fetchFilePatches(client, 'broken', 1), [])
})
