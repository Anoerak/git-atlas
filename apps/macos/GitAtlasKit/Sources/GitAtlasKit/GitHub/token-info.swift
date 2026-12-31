import Foundation

// What GitHub says about a token: whose it is, what it may do and when it stops working.
public struct TokenInfo: Sendable, Equatable {
  public var login: String
  public var name: String?
  // A classic token lists its scopes; a fine-grained one lists none.
  public var scopes: [String]
  public var expires: Date?
  // The organisation enforces SAML single sign-on and the token is not authorised for it.
  public var ssoRequired: Bool
  // Where GitHub asks that token to be authorised, when it said so.
  public var ssoURL: URL?
  // The profile picture GitHub shows, and the public email if the profile has one (the key to a Gravatar).
  public var avatarUrl: String?
  public var email: String?

  public var isClassic: Bool { !scopes.isEmpty }
  // Pull requests of private repositories and the inbox both need the repo scope on a classic token.
  public var missingRepoScope: Bool { isClassic && !scopes.contains("repo") }
}

// "2027-03-01 00:00:00 UTC", as GitHub's token expiry header writes it.
func parseTokenExpiry(_ text: String) -> Date? {
  let formatter = DateFormatter()
  formatter.locale = Locale(identifier: "en_US_POSIX")
  formatter.timeZone = TimeZone(identifier: "UTC")
  formatter.dateFormat = "yyyy-MM-dd HH:mm:ss 'UTC'"
  return formatter.date(from: text)
}

public func checkToken(_ client: GitHubClient) async throws -> TokenInfo {
  let page = try await client.restGet(client.resolve("/user"))
  guard let login = page.body["login"].string else { throw GitHubError.api(String(localized: "GitHub did not say who the token belongs to", bundle: .module)) }
  return TokenInfo(
    login: login, name: page.body["name"].string,
    scopes: (page.headers["x-oauth-scopes"] ?? "").split(separator: ",").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty },
    expires: page.headers["github-authentication-token-expiration"].flatMap(parseTokenExpiry),
    ssoRequired: page.headers["x-github-sso"] != nil, ssoURL: ssoAuthorizeURL(header: page.headers["x-github-sso"]),
    avatarUrl: page.body["avatar_url"].string, email: page.body["email"].string
  )
}
