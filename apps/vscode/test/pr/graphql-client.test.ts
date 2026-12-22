import assert from 'node:assert/strict'
import { test } from 'node:test'
import { AuthError, GitHubError, NetworkError, RateLimitError, SamlError } from '../../src/core/pr/github/errors.ts'
import { createGraphqlClient } from '../../src/core/pr/github/graphql-client.ts'

type Step = Response | Error

const NOW = Date.parse('2026-11-18T10:00:00Z')

function respond(status: number, body: unknown = {}, headers: Record<string, string> = {}): Response {
  return new Response(typeof body === 'string' ? body : JSON.stringify(body), { status, headers })
}

const ok = (data: unknown = { viewer: { login: 'sam' } }, errors?: unknown): Response => respond(200, { data, errors })

function setup(steps: Step[], token: string | null = 'secret') {
  const calls: { url: string; init: RequestInit | undefined }[] = []
  const sleeps: number[] = []
  const retries: string[] = []
  const fetchFn: typeof fetch = async (input, init) => {
    calls.push({ url: String(input), init })
    const step = steps.shift()
    if (!step) throw new Error('unexpected extra request')
    if (step instanceof Error) throw step
    return step
  }
  const client = createGraphqlClient({
    endpoint: 'https://api.tenant.ghe.com/graphql',
    getToken: async () => token ?? undefined,
    fetchFn,
    sleep: async (ms) => void sleeps.push(ms),
    now: () => NOW,
    onRetry: (message) => retries.push(message),
  })
  return { client, calls, sleeps, retries }
}

test('sends an authorised POST and returns data', async () => {
  const { client, calls } = setup([ok()])
  const result = await client.request('query { viewer { login } }', { a: 1 })
  assert.deepEqual(result, { data: { viewer: { login: 'sam' } }, warnings: [], samlBlocked: false })
  assert.equal(calls[0]?.url, 'https://api.tenant.ghe.com/graphql')
  assert.equal(calls[0]?.init?.method, 'POST')
  assert.equal((calls[0]?.init?.headers as Record<string, string>).Authorization, 'bearer secret')
  assert.deepEqual(JSON.parse(String(calls[0]?.init?.body)), { query: 'query { viewer { login } }', variables: { a: 1 } })
})

test('partial results come back with warnings', async () => {
  const { client } = setup([ok({ search: {} }, [{ message: 'Could not resolve to a Repository' }])])
  const result = await client.request('q', {})
  assert.deepEqual(result.warnings, ['Could not resolve to a Repository'])
  assert.equal(result.samlBlocked, false)
})

const SAML_TEXT = 'Resource protected by organization SAML enforcement. You must grant your OAuth token access to this organization.'

test('a SAML error next to data is reported as samlBlocked, not as a warning', async () => {
  const { client } = setup([ok({ search: {} }, [{ type: 'FORBIDDEN', message: SAML_TEXT }, { message: 'Other problem' }])])
  const result = await client.request('q', {})
  assert.equal(result.samlBlocked, true)
  assert.deepEqual(result.warnings, ['Other problem'])
})

test('the saml_failure extension is recognised whatever the wording', async () => {
  const { client } = setup([ok({ search: {} }, [{ message: 'Forbidden', extensions: { saml_failure: true } }])])
  const result = await client.request('q', {})
  assert.equal(result.samlBlocked, true)
  assert.deepEqual(result.warnings, [])
})

test('a SAML error without data is a SamlError', async () => {
  const { client } = setup([respond(200, { data: null, errors: [{ type: 'FORBIDDEN', message: SAML_TEXT }] })])
  await assert.rejects(client.request('q', {}), SamlError)
})

test('a word that only contains the letters is not taken for SAML', async () => {
  const { client } = setup([ok({ search: {} }, [{ message: 'Resource limits exceeded for ISAMLX' }])])
  assert.equal((await client.request('q', {})).samlBlocked, false)
})

test('a missing token is an auth error and sends nothing', async () => {
  const { client, calls } = setup([], null)
  await assert.rejects(client.request('q', {}), AuthError)
  assert.equal(calls.length, 0)
})

test('401 is an auth error without retries', async () => {
  const { client, sleeps } = setup([respond(401)])
  await assert.rejects(client.request('q', {}), AuthError)
  assert.deepEqual(sleeps, [])
})

test('a server error is retried with exponential backoff', async () => {
  const { client, sleeps, retries } = setup([respond(502), respond(500), ok()])
  await client.request('q', {})
  assert.deepEqual(sleeps, [1000, 2000])
  assert.equal(retries.length, 2)
})

test('persistent server errors end as a network error', async () => {
  const { client, sleeps } = setup([respond(503), respond(503), respond(503)])
  await assert.rejects(client.request('q', {}), NetworkError)
  assert.deepEqual(sleeps, [1000, 2000])
})

test('a thrown fetch failure is retried and then reported as a network error', async () => {
  const { client } = setup([new TypeError('fetch failed'), new TypeError('fetch failed'), new TypeError('fetch failed')])
  await assert.rejects(client.request('q', {}), (error: Error) => error instanceof NetworkError && /fetch failed/.test(error.message))
})

test('a short Retry-After wait is honoured', async () => {
  const { client, sleeps } = setup([respond(403, {}, { 'retry-after': '2' }), ok()])
  await client.request('q', {})
  assert.deepEqual(sleeps, [2000])
})

test('a long rate-limit wait is reported with its reset time instead of blocking', async () => {
  const { client, sleeps } = setup([respond(403, {}, { 'x-ratelimit-remaining': '0', 'x-ratelimit-reset': String(NOW / 1000 + 600) })])
  await assert.rejects(client.request('q', {}), (error: unknown) => {
    assert.ok(error instanceof RateLimitError)
    assert.equal(error.retryAt.getTime(), NOW + 600_000)
    return true
  })
  assert.deepEqual(sleeps, [])
})

test('429 without hints is reported as a rate limit', async () => {
  const { client } = setup([respond(429)])
  await assert.rejects(client.request('q', {}), RateLimitError)
})

test('403 without rate-limit headers is an access error', async () => {
  const { client } = setup([respond(403)])
  await assert.rejects(client.request('q', {}), GitHubError)
})

test('a GraphQL RATE_LIMITED error is a rate-limit error', async () => {
  const { client } = setup([respond(200, { errors: [{ type: 'RATE_LIMITED', message: 'slow down' }] })])
  await assert.rejects(client.request('q', {}), RateLimitError)
})

test('errors without data fail with the first message', async () => {
  const { client } = setup([respond(200, { errors: [{ message: 'Field x does not exist' }] })])
  await assert.rejects(client.request('q', {}), (error: Error) => error instanceof GitHubError && error.message === 'Field x does not exist')
})

test('an unreadable body is a GitHub error', async () => {
  const { client } = setup([respond(200, 'not json')])
  await assert.rejects(client.request('q', {}), GitHubError)
})
