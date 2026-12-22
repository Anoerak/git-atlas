import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildScopeQualifiers, buildSearchJobs, chunk, REPOS_PER_QUERY } from '../../src/core/pr/github/search-queries.ts'

const repos = (count: number): string[] => Array.from({ length: count }, (_, index) => `acme/repo${index + 1}`)

test('chunk splits into groups of the given size', () => {
  assert.deepEqual(chunk([1, 2, 3, 4, 5], 2), [[1, 2], [3, 4], [5]])
  assert.deepEqual(chunk([], 5), [])
})

test('repos are grouped in queries of at most five repo qualifiers', () => {
  const qualifiers = buildScopeQualifiers({ repos: repos(7), orgs: [] })
  assert.equal(REPOS_PER_QUERY, 5)
  assert.equal(qualifiers.length, 2)
  assert.equal(qualifiers[0]?.split(' ').length, 5)
  assert.equal(qualifiers[1], 'repo:acme/repo6 repo:acme/repo7')
})

test('each organization gets its own query that skips archived repos', () => {
  const qualifiers = buildScopeQualifiers({ repos: repos(1), orgs: ['acme', 'other'] })
  assert.deepEqual(qualifiers, ['repo:acme/repo1', 'org:acme archived:false', 'org:other archived:false'])
})

test('every scope yields one authored and one review-requested search', () => {
  const jobs = buildSearchJobs({ repos: repos(6), orgs: [] })
  assert.equal(jobs.length, 4)
  assert.deepEqual(
    jobs.map((job) => job.kind),
    ['mine', 'review', 'mine', 'review'],
  )
})

test('the review search leaves drafts out and the authored search keeps them', () => {
  const [mine, review] = buildSearchJobs({ repos: ['acme/app'], orgs: [] })
  assert.equal(mine?.query, 'is:pr is:open sort:updated-desc author:@me repo:acme/app')
  assert.equal(review?.query, 'is:pr is:open -is:draft sort:updated-desc review-requested:@me repo:acme/app')
})

test('nothing to search gives no jobs', () => {
  assert.deepEqual(buildSearchJobs({ repos: [], orgs: [] }), [])
})
