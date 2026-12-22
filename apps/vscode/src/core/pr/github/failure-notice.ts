import { formatClock } from '../format/age.ts'
import type { Notice } from '../model/snapshot.ts'
import { AuthError, NetworkError, RateLimitError, SamlError } from './errors.ts'

function staleSuffix(staleSince: Date | undefined): string {
  return staleSince ? ` Stale since ${formatClock(staleSince)}.` : ''
}

export function samlNotice(staleSince?: Date): Notice {
  return {
    level: 'error',
    code: 'saml',
    text: `⚠️ GitHub refused the sign-in token because of SAML single sign-on, so some results may be missing. Run "Git Atlas: Sign In Again" and sign in with single sign-on when GitHub asks.${staleSuffix(staleSince)}`,
  }
}

export function describeFailure(error: unknown, staleSince: Date | undefined): Notice {
  if (error instanceof AuthError) {
    return { level: 'error', text: `⚠️ GitHub sign-in is missing or expired. Run "Git Atlas: Sign In to GitHub".${staleSuffix(staleSince)}` }
  }
  if (error instanceof SamlError) return samlNotice(staleSince)
  if (error instanceof RateLimitError) {
    return { level: 'warning', text: `⚠️ GitHub rate limit reached. Retrying after ${formatClock(error.retryAt)}.${staleSuffix(staleSince)}` }
  }
  if (error instanceof NetworkError) {
    return { level: 'warning', text: `⚠️ Cannot reach GitHub (${error.message}).${staleSuffix(staleSince)}` }
  }
  const message = error instanceof Error ? error.message : String(error)
  return { level: 'error', text: `⚠️ ${message}.${staleSuffix(staleSince)}` }
}
