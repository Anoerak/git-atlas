import assert from 'node:assert/strict'
import { test } from 'node:test'
import { fetchPullRequests } from '../../src/core/pr/github/fetch-pull-requests.ts'
import type { GraphqlClient, GraphqlResponse } from '../../src/core/pr/github/graphql-client.ts'

function prNode(number: number, repo = 'acme/app'): Record<string, unknown> {
  return {
    __typename: 'PullRequest',
    number,
    title: `PR ${number}`,
    url: `https://example.ghe.com/${repo}/pull/${number}`,
    updatedAt: '2026-11-17T10:00:00Z',
    repository: { nameWithOwner: repo },
  }
}

function page(nodes: unknown[], endCursor?: string): GraphqlResponse {
  return {
    data: { search: { nodes, pageInfo: { hasNextPage: endCursor !== undefined, endCursor: endCursor ?? null } } },
    warnings: [],
    samlBlocked: false,
  }
}

type Handler = (query: string, after: string | null) => GraphqlResponse

function fakeClient(handler: Handler): { client: GraphqlClient; queries: string[] } {
  const queries: string[] = []
  const client: GraphqlClient = {
    async request(_document, variables) {
      const query = String(variables.q)
      queries.push(query)
      return handler(query, (variables.after as string | null) ?? null)
    },
  }
  return { client, queries }
}

const scope = { repos: ['acme/app'], orgs: [], excludePatterns: [] }

test('separates authored from review-requested results', async () => {
  const { client } = fakeClient((query) => (query.includes('author:@me') ? page([prNode(1)]) : page([prNode(2)])))
  const result = await fetchPullRequests(client, scope)
  assert.deepEqual(result.mine.map((pr) => pr.number), [1])
  assert.deepEqual(result.review.map((pr) => pr.number), [2])
})

test('follows pagination until the last page', async () => {
  const { client, queries } = fakeClient((query, after) => {
    if (!query.includes('author:@me')) return page([])
    return after === null ? page([prNode(1), prNode(2)], 'cursor-1') : page([prNode(3)])
  })
  const result = await fetchPullRequests(client, scope)
  assert.deepEqual(result.mine.map((pr) => pr.number), [1, 2, 3])
  assert.equal(queries.filter((query) => query.includes('author:@me')).length, 2)
})

test('a pull request returned by several searches appears once', async () => {
  const { client } = fakeClient((query) => (query.includes('repo:acme/r1') || query.includes('org:acme') ? page([prNode(7)]) : page([])))
  const result = await fetchPullRequests(client, { repos: ['acme/r1'], orgs: ['acme'], excludePatterns: [] })
  assert.equal(result.mine.length, 1)
})

test('six repos need two search chunks per kind', async () => {
  const { client, queries } = fakeClient(() => page([]))
  await fetchPullRequests(client, { repos: ['a/1', 'a/2', 'a/3', 'a/4', 'a/5', 'a/6'], orgs: [], excludePatterns: [] })
  assert.equal(queries.length, 4)
})

test('excluded repos are dropped even when an organization search returns them', async () => {
  const { client } = fakeClient((query) => (query.includes('author:@me') ? page([prNode(1, 'acme/app'), prNode(2, 'acme/old-archive')]) : page([])))
  const result = await fetchPullRequests(client, { repos: [], orgs: ['acme'], excludePatterns: ['acme/*-archive'] })
  assert.deepEqual(result.mine.map((pr) => pr.repo), ['acme/app'])
})

test('warnings are collected once', async () => {
  const { client } = fakeClient(() => ({ ...page([]), warnings: ['Something partial'] }))
  const result = await fetchPullRequests(client, scope)
  assert.deepEqual(result.warnings, ['Something partial'])
  assert.equal(result.samlBlocked, false)
})

test('one blocked search marks the whole result as samlBlocked and keeps what was found', async () => {
  const { client } = fakeClient((query) =>
    query.includes('author:@me') ? { ...page([prNode(1, 'acme/app')]), samlBlocked: true } : page([]),
  )
  const result = await fetchPullRequests(client, scope)
  assert.equal(result.samlBlocked, true)
  assert.deepEqual(result.mine.map((pr) => pr.repo), ['acme/app'])
})

test('a failing search fails the whole fetch', async () => {
  const { client } = fakeClient((query) => {
    if (query.includes('review-requested')) throw new Error('rate limited')
    return page([])
  })
  await assert.rejects(fetchPullRequests(client, scope), /rate limited/)
})

test('a response without a search result is an error', async () => {
  const client: GraphqlClient = { request: async () => ({ data: {}, warnings: [], samlBlocked: false }) }
  await assert.rejects(fetchPullRequests(client, scope), /missing search result/)
})
