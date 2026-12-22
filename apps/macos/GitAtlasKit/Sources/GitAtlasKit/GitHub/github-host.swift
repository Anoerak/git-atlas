import Foundation

// Where the API of a GitHub host lives. github.com and GitHub Enterprise Cloud with data residency (`<tenant>.ghe.com`)
// serve it from api.<host>; self-hosted Enterprise Server serves it under /api on the host itself.
public struct GitHubEndpoints: Sendable, Equatable {
  public static let dotCom = "github.com"

  public let host: String
  public let graphql: URL
  public let rest: URL
  // Where the sign-in endpoints live: the host itself, also for the api.<host> ones.
  public let login: URL

  // Accepts a bare host or a URL such as https://acme.ghe.com/
  public static func normalizeHost(_ input: String) -> String {
    var text = input.trimmingCharacters(in: .whitespacesAndNewlines)
    if let range = text.range(of: "^[A-Za-z][A-Za-z0-9+.-]*://", options: .regularExpression) { text.removeSubrange(range) }
    return (text.split(separator: "/", omittingEmptySubsequences: false).first.map(String.init) ?? "").lowercased()
  }

  // `base` replaces the real API, for tests and a local stand-in server: GraphQL at <base>/graphql, REST at <base>.
  public init(host: String, base: URL? = nil) {
    let host = GitHubEndpoints.normalizeHost(host).isEmpty ? GitHubEndpoints.dotCom : GitHubEndpoints.normalizeHost(host)
    self.host = host
    login = base ?? URL(string: "https://\(host)")!
    if let base {
      graphql = base.appendingPathComponent("graphql")
      rest = base
    } else if host == GitHubEndpoints.dotCom {
      graphql = URL(string: "https://api.github.com/graphql")!
      rest = URL(string: "https://api.github.com")!
    } else if host.hasSuffix(".ghe.com") {
      graphql = URL(string: "https://api.\(host)/graphql")!
      rest = URL(string: "https://api.\(host)")!
    } else {
      graphql = URL(string: "https://\(host)/api/graphql")!
      rest = URL(string: "https://\(host)/api/v3")!
    }
  }

  // The page that lists a person's classic tokens, where each can be authorised for an organisation's single sign-on.
  public var tokensPage: URL { URL(string: "https://\(host)/settings/tokens")! }

  // The page where a classic token with the scopes the app reads is created.
  public var newTokenPage: URL {
    URL(string: "https://\(host)/settings/tokens/new?scopes=repo,read:org&description=Git%20Atlas")!
  }
}
