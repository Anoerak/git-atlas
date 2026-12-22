import assert from 'node:assert/strict'
import { test } from 'node:test'
import { buildResolveDocument, resolveCanonicalNames } from '../../src/core/pr/github/canonical-names.ts'
import type { GraphqlClient, GraphqlResponse } from '../../src/core/pr/github/graphql-client.ts'
import { buildRepoSet, canonicalizeRepoSet } from '../../src/core/pr/repos/repo-set.ts'

type Call = { document: string; variables: Record<string, unknown> }

function fakeClient(answer: (variables: Record<string, unknown>) => GraphqlResponse): { client: GraphqlClient; calls: Call[] } {
  const calls: Call[] = []
  const client: GraphqlClient = {
    async request(document, variables) {
      calls.push({ document, variables })
      return answer(variables)
    },
  }
  return { client, calls }
}

const found = (nameWithOwner: string) => ({ nameWithOwner })

test('the lookup document has one aliased repository field per slug', () => {
  const document = buildResolveDocument(2)
  assert.match(document, /\$o0: String!, \$n0: String!, \$o1: String!, \$n1: String!/)
  assert.match(document, /r0: repository\(owner: \$o0, name: \$n0\) \{ nameWithOwner \}/)
  assert.match(document, /r1: repository\(owner: \$o1, name: \$n1\) \{ nameWithOwner \}/)
})

test('renamed, recased and unknown repositories are resolved', async () => {
  const { client, calls } = fakeClient(() => ({
    data: { r0: found('acme/pixel-forge'), r1: found('acme/harbor-api'), r2: null },
    warnings: ["Could not resolve to a Repository with the name 'acme/gone'."],
    samlBlocked: false,
  }))
  const names = await resolveCanonicalNames(client, ['acme/pixel-forge-beta', 'acme/Harbor-Api', 'acme/gone'])
  assert.deepEqual([...names], [
    ['acme/pixel-forge-beta', 'acme/pixel-forge'],
    ['acme/harbor-api', 'acme/harbor-api'],
  ])
  assert.deepEqual(calls[0]?.variables, { o0: 'acme', n0: 'pixel-forge-beta', o1: 'acme', n1: 'Harbor-Api', o2: 'acme', n2: 'gone' })
})

test('lookups are sent in groups of 25', async () => {
  const { client, calls } = fakeClient(() => ({ data: {}, warnings: [], samlBlocked: false }))
  await resolveCanonicalNames(client, Array.from({ length: 30 }, (_, index) => `acme/repo-${index}`))
  assert.equal(calls.length, 2)
  assert.equal(Object.keys(calls[0]?.variables ?? {}).length, 50)
  assert.equal(Object.keys(calls[1]?.variables ?? {}).length, 10)
})

test('no slugs means no request', async () => {
  const { client, calls } = fakeClient(() => ({ data: {}, warnings: [], samlBlocked: false }))
  assert.equal((await resolveCanonicalNames(client, [])).size, 0)
  assert.equal(calls.length, 0)
})

test('a request failure is passed on', async () => {
  const client: GraphqlClient = { request: async () => Promise.reject(new Error('boom')) }
  await assert.rejects(resolveCanonicalNames(client, ['acme/app']), /boom/)
})

test('an old name and its new name merge into one entry with all spellings', () => {
  const set = buildRepoSet({
    explicit: ['acme/pixel-forge'],
    detected: ['acme/pixel-forge-beta', 'acme/harbor-api'],
    excludePatterns: [],
  })
  const merged = canonicalizeRepoSet(set, new Map([['acme/pixel-forge-beta', 'acme/pixel-forge']]), [])
  assert.deepEqual(merged.repos.map((repo) => repo.slug), ['acme/harbor-api', 'acme/pixel-forge'])
  const forge = merged.repos[1]
  assert.deepEqual(forge?.origins, ['explicit', 'detected'])
  assert.deepEqual(forge?.names, ['acme/pixel-forge', 'acme/pixel-forge-beta'])
})

test('exclusions are applied to the canonical name as well', () => {
  const set = buildRepoSet({ explicit: [], detected: ['acme/pixel-forge-beta'], excludePatterns: ['acme/other'] })
  const result = canonicalizeRepoSet(set, new Map([['acme/pixel-forge-beta', 'acme/pixel-forge']]), ['acme/pixel-*', 'acme/other'])
  assert.deepEqual(result.repos, [])
  assert.deepEqual(result.excluded, ['acme/pixel-forge'])
})

test('unresolved repositories stay as given and earlier exclusions and invalid entries are kept', () => {
  const set = buildRepoSet({ explicit: ['acme/app', 'nope'], detected: ['acme/old-archive'], excludePatterns: ['acme/*-archive'] })
  const result = canonicalizeRepoSet(set, new Map(), ['acme/*-archive'])
  assert.deepEqual(result.repos.map((repo) => repo.slug), ['acme/app'])
  assert.deepEqual(result.excluded, ['acme/old-archive'])
  assert.deepEqual(result.invalid, ['nope'])
})
