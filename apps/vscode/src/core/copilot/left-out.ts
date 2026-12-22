export type LeftOutReason = 'lock' | 'minified' | 'secret'

const LOCK = /(^|\/)(package-lock\.json|npm-shrinkwrap\.json|yarn\.lock|pnpm-lock\.yaml|composer\.lock|Gemfile\.lock|Cargo\.lock|poetry\.lock|Pipfile\.lock|go\.sum|bun\.lockb?|flake\.lock)$|\.lock$/
const MINIFIED = /\.min\.(js|css)$|\.map$/
const ENV_FILE = /(^|\/)\.env(\.[\w.-]+)?$/
const ENV_SAMPLE = /\.(example|sample|template|dist)$/
const KEY_FILE = /\.(pem|key|p12|pfx|jks|keystore)$|(^|\/)id_(rsa|dsa|ecdsa|ed25519)(\.pub)?$/
const CREDENTIALS = /(^|\/)(\.npmrc|\.netrc|\.pypirc|credentials(\.\w+)?|secrets?(\.\w+)?)$/i

// Why a staged file is not sent to the model; null when it is.
export function leftOutReason(path: string): LeftOutReason | null {
  if (ENV_FILE.test(path)) return ENV_SAMPLE.test(path) ? null : 'secret'
  if (KEY_FILE.test(path) || CREDENTIALS.test(path)) return 'secret'
  if (LOCK.test(path)) return 'lock'
  if (MINIFIED.test(path)) return 'minified'
  return null
}

export function leftOutText(reasons: LeftOutReason[]): string {
  const secret = reasons.includes('secret')
  const bulky = reasons.some((reason) => reason !== 'secret')
  if (secret && bulky) return 'lock files, minified files and files that may hold secrets'
  return secret ? 'files that may hold secrets' : 'lock files and minified files'
}
