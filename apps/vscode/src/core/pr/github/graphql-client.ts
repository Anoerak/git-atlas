import { AuthError, GitHubError, NetworkError, RateLimitError, SamlError } from './errors.ts'
import { asArray, asRecord, asString } from './json.ts'
import type { JsonRecord } from './json.ts'
import { rateLimitWaitMs, SECONDARY_LIMIT_WAIT_MS } from './rate-limit.ts'

export interface GraphqlResponse {
  data: JsonRecord
  // Messages of errors that came with data. SAML errors are reported by `samlBlocked` instead.
  warnings: string[]
  samlBlocked: boolean
}

export interface GraphqlClient {
  request(query: string, variables: JsonRecord): Promise<GraphqlResponse>
}

export interface GraphqlClientOptions {
  endpoint: string
  getToken: () => Promise<string | undefined>
  fetchFn?: typeof fetch
  sleep?: (ms: number) => Promise<void>
  now?: () => number
  onRetry?: (message: string) => void
}

type Attempt = { done: GraphqlResponse } | { retry: { waitMs: number; error: Error } }

const MAX_ATTEMPTS = 3
const BASE_BACKOFF_MS = 1000
const MAX_WAIT_MS = 30_000
function defaultSleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms))
}

const SAML_MESSAGE = /\bSAML\b/i

function errorMessage(error: JsonRecord | undefined): string {
  return asString(error?.message) ?? 'Unknown GraphQL error'
}

function isSamlError(error: JsonRecord | undefined): boolean {
  return asRecord(error?.extensions)?.saml_failure === true || SAML_MESSAGE.test(errorMessage(error))
}

function readBody(body: unknown, nowMs: number): GraphqlResponse {
  const record = asRecord(body)
  const errors = asArray(record?.errors).map(asRecord)
  if (errors.some((error) => error?.type === 'RATE_LIMITED')) {
    throw new RateLimitError('GitHub API rate limit reached', new Date(nowMs + SECONDARY_LIMIT_WAIT_MS))
  }
  const samlBlocked = errors.some(isSamlError)
  const data = asRecord(record?.data)
  if (!data) {
    if (samlBlocked) throw new SamlError('GitHub refused the token because of SAML single sign-on')
    throw new GitHubError(errors.length > 0 ? errorMessage(errors[0]) : 'GitHub returned no data')
  }
  return { data, warnings: errors.filter((error) => !isSamlError(error)).map(errorMessage), samlBlocked }
}

export function createGraphqlClient(options: GraphqlClientOptions): GraphqlClient {
  const fetchFn = options.fetchFn ?? fetch
  const sleep = options.sleep ?? defaultSleep
  const now = options.now ?? Date.now

  async function attemptOnce(query: string, variables: JsonRecord, attempt: number): Promise<Attempt> {
    const token = await options.getToken()
    if (!token) throw new AuthError('Not signed in to GitHub')

    const backoffMs = BASE_BACKOFF_MS * 2 ** (attempt - 1)
    let response: Response
    try {
      response = await fetchFn(options.endpoint, {
        method: 'POST',
        headers: {
          Authorization: `bearer ${token}`,
          'Content-Type': 'application/json',
          'User-Agent': 'pr-overview-vscode',
        },
        body: JSON.stringify({ query, variables }),
      })
    } catch (error) {
      const reason = error instanceof Error ? error.message : String(error)
      return { retry: { waitMs: backoffMs, error: new NetworkError(`Network error: ${reason}`) } }
    }

    if (response.status === 401) throw new AuthError('GitHub rejected the sign-in token')
    if (response.status === 403 || response.status === 429) {
      const waitMs = rateLimitWaitMs(response.headers, now())
      if (waitMs === undefined && response.status === 403) throw new GitHubError('GitHub denied access (403)')
      const wait = waitMs ?? SECONDARY_LIMIT_WAIT_MS
      const error = new RateLimitError('GitHub rate limit reached', new Date(now() + wait))
      if (wait > MAX_WAIT_MS) throw error
      return { retry: { waitMs: wait, error } }
    }
    if (response.status >= 500) {
      return { retry: { waitMs: backoffMs, error: new NetworkError(`GitHub is unavailable (${response.status})`) } }
    }
    if (!response.ok) throw new GitHubError(`GitHub returned ${response.status}`)

    try {
      return { done: readBody(await response.json(), now()) }
    } catch (error) {
      if (error instanceof SyntaxError) throw new GitHubError('GitHub returned an unreadable response')
      throw error
    }
  }

  return {
    async request(query, variables) {
      for (let attempt = 1; ; attempt += 1) {
        const result = await attemptOnce(query, variables, attempt)
        if ('done' in result) return result.done
        if (attempt >= MAX_ATTEMPTS) throw result.retry.error
        options.onRetry?.(`${result.retry.error.message}; retrying in ${Math.round(result.retry.waitMs / 1000)}s`)
        await sleep(result.retry.waitMs)
      }
    },
  }
}
