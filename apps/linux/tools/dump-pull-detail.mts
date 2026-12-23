// node dump-pull-detail.mts
// The extension's own mapping of a pull request detail node, run on the invented board data of the macOS stand-in and on some odd nodes,
// as JSON on stdout: each case has the raw node and what the extension makes of it. The Rust tests run it and compare.
// GIT_ATLAS_EXTENSION points at the extension folder (default: apps/vscode).
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const extension = process.env.GIT_ATLAS_EXTENSION ?? resolve(import.meta.dirname, '../../vscode')
const { mapPullDetail } = await import(pathToFileURL(join(extension, 'src/core/pr/github/pull-detail-mapper.ts')).href)
const { details } = await import(pathToFileURL(resolve(import.meta.dirname, '../../macos/tools/github-board.mts')).href)

const run = (name: string | null, status: string, conclusion: string | null = null, startedAt: string | null = null, completedAt: string | null = null) =>
  ({ __typename: 'CheckRun', name, status, conclusion, startedAt, completedAt })
const context = (name: string | null, state: string) => ({ __typename: 'StatusContext', context: name, state, createdAt: '2026-12-16T08:00:00Z' })

const odd: Record<string, Record<string, unknown>> = {
  'odd#1': {
    number: 1, url: 'https://github.com/a/odd/pull/1', title: 'Odd checks', state: 'CLOSED', isDraft: true, reviewDecision: null, mergeable: 'UNKNOWN',
    createdAt: '2026-12-01T10:00:00Z', headRefName: 'odd', baseRefName: 'main', additions: 3, deletions: 1, changedFiles: 4,
    reviewRequests: { nodes: [
      { requestedReviewer: { __typename: 'User', login: 'priya-n', name: 'Priya N.' } },
      { requestedReviewer: { __typename: 'User', login: 'devon-t', name: '' } },
      { requestedReviewer: { __typename: 'Team', name: 'core' } },
      { requestedReviewer: null },
    ] },
    commits: { nodes: [{ commit: { statusCheckRollup: { contexts: { nodes: [
      run('a', 'COMPLETED', 'SUCCESS', '2026-12-16T08:00:00Z', '2026-12-16T08:01:10Z'), run('b', 'COMPLETED', 'NEUTRAL'), run('c', 'COMPLETED', 'SKIPPED'),
      run('d', 'COMPLETED', 'FAILURE'), run('e', 'COMPLETED', 'CANCELLED'), run('f', 'COMPLETED', 'TIMED_OUT'), run('g', 'COMPLETED', 'ACTION_REQUIRED'),
      run('h', 'COMPLETED', null), run('i', 'IN_PROGRESS'), run('j', 'QUEUED'), run('k', 'WAITING'), run(null, 'COMPLETED', 'SUCCESS'),
      context('ci/x', 'SUCCESS'), context('ci/y', 'FAILURE'), context('ci/z', 'ERROR'), context('ci/w', 'PENDING'), context('ci/v', 'EXPECTED'), context(null, 'SUCCESS'),
      { __typename: 'Other', name: 'strange' },
    ] } } } }] },
    files: { nodes: [
      { path: 'a.txt', additions: 1, deletions: 2, changeType: 'ADDED' }, { path: 'b.txt', additions: 0, deletions: 0, changeType: 'DELETED' },
      { path: 'c.txt', additions: 4, deletions: 4, changeType: 'RENAMED' }, { path: 'd.txt', additions: 2, deletions: 0, changeType: 'COPIED' },
      { path: 'e.txt', additions: 0, deletions: 0, changeType: 'CHANGED' }, { path: 'f.txt', additions: 5, deletions: 5, changeType: 'MODIFIED' },
      { path: 'g.txt', changeType: 'SOMETHING' }, { additions: 1, deletions: 1, changeType: 'ADDED' },
    ] },
  },
  'odd#2': { number: 2, url: 'https://github.com/a/odd/pull/2', state: 'MERGED', reviewDecision: 'APPROVED', mergeable: 'MERGEABLE', author: { login: 'mira-k' } },
  'odd#3': { number: 3, url: 'https://github.com/a/odd/pull/3', reviewDecision: 'CHANGES_REQUESTED', mergeable: 'CONFLICTING' },
  'odd#4': { number: 4, url: 'https://github.com/a/odd/pull/4', reviewDecision: 'REVIEW_REQUIRED' },
  'odd#5': { url: 'https://github.com/a/odd/pull/5' },
  'odd#6': { number: 6 },
}

const cases = Object.entries({ ...details, ...odd }).map(([key, node]) => {
  const repo = key.startsWith('odd#') ? 'a/odd' : `lumen-labs/${key.split('#')[0]}`
  const mapped = mapPullDetail(node, repo) ?? null
  return {
    key, repo, node,
    mapped: mapped && {
      number: mapped.number, title: mapped.title, url: mapped.url, state: mapped.state, isDraft: mapped.isDraft, author: mapped.author, createdAt: mapped.createdAt,
      branch: mapped.branch, base: mapped.base, additions: mapped.additions, deletions: mapped.deletions, changedFiles: mapped.changedFiles,
      review: mapped.review, mergeable: mapped.mergeable,
      requested: mapped.reviewers.filter((who: { state: string }) => who.state === 'requested').map((who: { label: string }) => who.label),
      checks: mapped.checks.map((check: { name: string; status: string; startedAt?: string; completedAt?: string }) => ({ name: check.name, status: check.status, startedAt: check.startedAt ?? null, completedAt: check.completedAt ?? null })),
      files: mapped.files.map((file: { path: string; status: string; additions: number; deletions: number }) => ({ path: file.path, status: file.status, additions: file.additions, deletions: file.deletions })),
    },
  }
})

process.stdout.write(JSON.stringify({ cases }))
