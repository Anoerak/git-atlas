import { AuthError, GitHubError, NetworkError, RateLimitError, SamlError } from './errors.ts'
import { rateLimitWaitMs, SECONDARY_LIMIT_WAIT_MS } from './rate-limit.ts'

export interface RestPage {
  body: unknown
  // Absolute URL of the next page, when GitHub sent one.
  next: string | undefined
}

export interface RestClient {
  get(url: string): Promise<RestPage>
  send(method: 'PATCH' | 'PUT' | 'DELETE', url: string, body?: unknown): Promise<void>
  resolve(path: string): string
}

export interface RestClientOptions {
  baseUrl: string
  getToken: () => Promise<string | undefined>
  fetchFn?: typeof fetch
  now?: () => number
}

const SAML_TEXT = /\bSAML\b/i

function nextLink(header: string | null): string | undefined {
  const match = header?.split(',').map((part) => /<([^>]+)>;\s*rel="next"/.exec(part)).find((found) => found !== null)
  return match?.[1]
}

async function failure(response: Response, nowMs: number): Promise<Error> {
  if (response.status === 401) return new AuthError('GitHub rejected the sign-in token')
  const text = await response.text().catch(() => '')
  if (response.status === 403 && (response.headers.has('x-github-sso') || SAML_TEXT.test(text))) {
    return new SamlError('GitHub refused the token because of SAML single sign-on')
  }
  if (response.status === 403 || response.status === 429) {
    const waitMs = rateLimitWaitMs(response.headers, nowMs)
    if (waitMs === undefined && response.status === 403) return new GitHubError('GitHub denied access (403)')
    return new RateLimitError('GitHub rate limit reached', new Date(nowMs + (waitMs ?? SECONDARY_LIMIT_WAIT_MS)))
  }
  if (response.status >= 500) return new NetworkError(`GitHub is unavailable (${response.status})`)
  return new GitHubError(`GitHub returned ${response.status}`)
}

export function createRestClient(options: RestClientOptions): RestClient {
  const fetchFn = options.fetchFn ?? fetch
  const now = options.now ?? Date.now

  async function call(method: string, url: string, body: unknown): Promise<Response> {
    const token = await options.getToken()
    if (!token) throw new AuthError('Not signed in to GitHub')
    let response: Response
    try {
      response = await fetchFn(url, {
        method,
        headers: {
          Authorization: `bearer ${token}`,
          Accept: 'application/vnd.github+json',
          'User-Agent': 'pr-overview-vscode',
          ...(body === undefined ? {} : { 'Content-Type': 'application/json' }),
        },
        body: body === undefined ? undefined : JSON.stringify(body),
      })
    } catch (error) {
      throw new NetworkError(`Network error: ${error instanceof Error ? error.message : String(error)}`)
    }
    if (!response.ok) throw await failure(response, now())
    return response
  }

  return {
    resolve: (path) => `${options.baseUrl}${path}`,
    async get(url) {
      const response = await call('GET', url, undefined)
      let body: unknown
      try {
        body = await response.json()
      } catch {
        throw new GitHubError('GitHub returned an unreadable response')
      }
      return { body, next: nextLink(response.headers.get('link')) }
    },
    async send(method, url, body) {
      await call(method, url, body)
    },
  }
}
