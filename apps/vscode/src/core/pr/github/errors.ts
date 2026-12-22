export class AuthError extends Error {
  override name = 'AuthError'
}

export class NetworkError extends Error {
  override name = 'NetworkError'
}

export class GitHubError extends Error {
  override name = 'GitHubError'
}

// GitHub refused the token because the organization enforces SAML single sign-on and the token is not authorised for it.
export class SamlError extends Error {
  override name = 'SamlError'
}

export class RateLimitError extends Error {
  override name = 'RateLimitError'
  retryAt: Date

  constructor(message: string, retryAt: Date) {
    super(message)
    this.retryAt = retryAt
  }
}
