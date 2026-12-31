import Foundation

public enum GitHubError: Error, Sendable, Equatable {
  case notSignedIn
  case rejected
  // The organisation enforces SAML single sign-on and the token is not authorised for it.
  case saml
  case rateLimited(retryAt: Date)
  case network(String)
  case api(String)

  public var message: String {
    switch self {
    case .notSignedIn: String(localized: "Not signed in to GitHub", bundle: .module)
    case .rejected: String(localized: "GitHub rejected the sign-in token", bundle: .module)
    case .saml: String(localized: "GitHub refused the token because of SAML single sign-on", bundle: .module)
    case .rateLimited(let date): String(localized: "GitHub rate limit reached, retry after \(date.formatted(date: .omitted, time: .shortened))", bundle: .module)
    case .network(let text), .api(let text): text
    }
  }
}

// How long GitHub asks us to wait, from Retry-After or the reset time of an exhausted limit.
func rateLimitWait(headers: [String: String], now: Date) -> TimeInterval? {
  if let retryAfter = headers["retry-after"].flatMap(Double.init) { return retryAfter }
  if headers["x-ratelimit-remaining"] == "0", let reset = headers["x-ratelimit-reset"].flatMap(Double.init), reset > 0 {
    return max(0, reset - now.timeIntervalSince1970)
  }
  return nil
}

let secondaryLimitWait: TimeInterval = 60
