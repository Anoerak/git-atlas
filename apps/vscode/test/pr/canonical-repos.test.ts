import assert from 'node:assert/strict'
import { test } from 'node:test'
import { AuthError, GitHubError } from '../../src/core/pr/github/errors.ts'
import type { GraphqlClient } from '../../src/core/pr/github/graphql-client.ts'
import { buildRepoSet } from '../../src/core/pr/repos/repo-set.ts'
import { canonicalizeRepos } from '../../src/host/pr/canonical-repos.ts'

const resolved = () => ({
  repoSet: buildRepoSet({ explicit: ['acme/pixel-forge'], detected: ['acme/pixel-forge-beta'], excludePatterns: [] }),
  localRepos: [{ slug: 'acme/pixel-forge-beta', remoteSlug: 'acme/pixel-forge-beta', remote: 'origin', repoId: '/work/pixel-forge' }],
})

const answering = (data: Record<string, unknown>): GraphqlClient => ({ request: async () => ({ data, warnings: [], samlBlocked: false }) })

test('renamed repositories are merged, their local clone gets the canonical name and the rename is logged', async () => {
  const logs: string[] = []
  const client = answering({ r0: { nameWithOwner: 'acme/pixel-forge' }, r1: { nameWithOwner: 'acme/pixel-forge' } })
  const result = await canonicalizeRepos(client, resolved(), [], (message) => logs.push(message))

  assert.deepEqual(result.repoSet.repos.map((repo) => repo.slug), ['acme/pixel-forge'])
  assert.equal(result.localRepos[0]?.slug, 'acme/pixel-forge')
  assert.equal(result.localRepos[0]?.remoteSlug, 'acme/pixel-forge-beta', 'the remote keeps its own spelling')
  assert.deepEqual(logs, ['acme/pixel-forge-beta is now acme/pixel-forge'])
})

test('a GitHub error leaves the names as given instead of failing the refresh', async () => {
  const logs: string[] = []
  const client: GraphqlClient = { request: async () => Promise.reject(new GitHubError('Unexpected shape')) }
  const input = resolved()
  const result = await canonicalizeRepos(client, input, [], (message) => logs.push(message))

  assert.equal(result, input)
  assert.match(logs[0] ?? '', /not resolved.*Unexpected shape/)
})

test('sign-in and network problems still fail the refresh', async () => {
  const client: GraphqlClient = { request: async () => Promise.reject(new AuthError('rejected')) }
  await assert.rejects(canonicalizeRepos(client, resolved(), [], () => {}), AuthError)
})
