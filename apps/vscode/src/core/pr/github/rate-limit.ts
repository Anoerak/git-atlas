export const SECONDARY_LIMIT_WAIT_MS = 60_000

// How long GitHub asks us to wait, from Retry-After or the reset time of an exhausted limit.
export function rateLimitWaitMs(headers: Headers, nowMs: number): number | undefined {
  const retryAfter = headers.get('retry-after')
  if (retryAfter !== null && Number.isFinite(Number(retryAfter))) return Number(retryAfter) * 1000
  const reset = Number(headers.get('x-ratelimit-reset'))
  if (headers.get('x-ratelimit-remaining') === '0' && reset > 0) return Math.max(0, reset * 1000 - nowMs)
  return undefined
}
