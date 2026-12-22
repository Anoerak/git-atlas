export const GITHUB_COM = 'github.com'

export type AuthProviderId = 'github' | 'github-enterprise'

// Accepts a bare host or a URL such as https://acme.ghe.com/
export function normalizeHost(input: string): string {
  const withoutScheme = input.trim().replace(/^[a-z][a-z0-9+.-]*:\/\//i, '')
  return (withoutScheme.split('/')[0] ?? '').toLowerCase()
}

// An explicit setting wins, then the GitHub Enterprise URI used by VS Code sign-in, then github.com.
export function chooseHost(hostSetting: string, enterpriseUri: string): string {
  return normalizeHost(hostSetting) || normalizeHost(enterpriseUri) || GITHUB_COM
}

export function authProviderId(host: string): AuthProviderId {
  return host === GITHUB_COM ? 'github' : 'github-enterprise'
}

// GitHub Enterprise Cloud with data residency serves the API from api.<tenant>.ghe.com;
// self-hosted GitHub Enterprise Server serves it under /api on the host itself.
export function graphqlEndpoint(host: string): string {
  if (host === GITHUB_COM) return 'https://api.github.com/graphql'
  if (host.endsWith('.ghe.com')) return `https://api.${host}/graphql`
  return `https://${host}/api/graphql`
}

// The REST API lives next to the GraphQL one.
export function restEndpoint(host: string): string {
  if (host === GITHUB_COM) return 'https://api.github.com'
  if (host.endsWith('.ghe.com')) return `https://api.${host}`
  return `https://${host}/api/v3`
}
