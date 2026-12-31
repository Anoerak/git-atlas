import Foundation

public struct GraphqlResponse: Sendable {
  public var data: JSON
  // Messages of errors that came with data. SAML errors are reported by `samlBlocked` instead.
  public var warnings: [String]
  public var samlBlocked: Bool
}

public struct RestPage: Sendable {
  public var body: JSON
  public var headers: [String: String]
  // Absolute URL of the next page, when GitHub sent one.
  public var next: URL?
  public var notModified: Bool
}

// GraphQL and REST calls with the token of the signed-in user. Retries and waits follow the extension's rules.
public struct GitHubClient: Sendable {
  public let endpoints: GitHubEndpoints
  private let transport: any GitHubTransport
  private let token: @Sendable () async -> String?
  private let now: @Sendable () -> Date
  private let sleep: @Sendable (TimeInterval) async -> Void
  private let onRetry: (@Sendable (String) -> Void)?

  static let maxAttempts = 3
  static let baseBackoff: TimeInterval = 1
  static let maxWait: TimeInterval = 30

  public init(
    endpoints: GitHubEndpoints,
    transport: any GitHubTransport = URLSessionTransport(),
    token: @escaping @Sendable () async -> String?,
    now: @escaping @Sendable () -> Date = { Date() },
    sleep: @escaping @Sendable (TimeInterval) async -> Void = { try? await Task.sleep(for: .seconds($0)) },
    onRetry: (@Sendable (String) -> Void)? = nil
  ) {
    self.endpoints = endpoints
    self.transport = transport
    self.token = token
    self.now = now
    self.sleep = sleep
    self.onRetry = onRetry
  }

  public func resolve(_ path: String) -> URL { URL(string: endpoints.rest.absoluteString + path)! }

  private func request(_ url: URL, method: String, accept: String, body: Data?, etag: String? = nil) async throws -> URLRequest {
    guard let token = await token() else { throw GitHubError.notSignedIn }
    var request = URLRequest(url: url)
    request.httpMethod = method
    request.setValue("bearer \(token)", forHTTPHeaderField: "Authorization")
    request.setValue("git-atlas-macos", forHTTPHeaderField: "User-Agent")
    request.setValue(accept, forHTTPHeaderField: "Accept")
    if let etag { request.setValue(etag, forHTTPHeaderField: "If-None-Match") }
    if let body {
      request.httpBody = body
      request.setValue("application/json", forHTTPHeaderField: "Content-Type")
    }
    return request
  }

  private func send(_ request: URLRequest) async throws -> HTTPResult {
    do {
      return try await transport.send(request)
    } catch let error as GitHubError {
      throw error
    } catch is CancellationError {
      throw CancellationError()
    } catch let error as URLError where error.code == .cancelled {
      throw CancellationError()
    } catch {
      throw GitHubError.network(String(localized: "Network error: \(error.localizedDescription)", bundle: .module))
    }
  }

  private func failure(_ result: HTTPResult) -> GitHubError {
    let text = String(data: result.body, encoding: .utf8) ?? ""
    switch result.status {
    case 401: return .rejected
    case 403 where result.headers["x-github-sso"] != nil || text.range(of: "\\bSAML\\b", options: [.regularExpression, .caseInsensitive]) != nil:
      return .saml
    case 403, 429:
      let wait = rateLimitWait(headers: result.headers, now: now())
      if wait == nil && result.status == 403 { return .api(String(localized: "GitHub denied access (403)", bundle: .module)) }
      return .rateLimited(retryAt: now().addingTimeInterval(wait ?? secondaryLimitWait))
    case 500...: return .network(String(localized: "GitHub is unavailable (\(result.status))", bundle: .module))
    default: return .api(String(localized: "GitHub returned \(result.status)", bundle: .module))
    }
  }

  // MARK: Writes
  // A write is sent once: a repeat after a lost answer could post twice. A refusal carries GitHub's own sentence.

  public func restWrite(_ method: String, _ url: URL, body: JSON?) async throws -> JSON {
    let result = try await send(try await request(url, method: method, accept: "application/vnd.github+json", body: try body?.data()))
    guard (200..<300).contains(result.status) else { throw writeFailure(result) }
    return (try? JSON(data: result.body)) ?? .null
  }

  // GraphQL answers 200 with `errors` when it refuses, so the mutation's own payload is required.
  public func mutate(_ document: String, field: String, variables: [String: JSON]) async throws {
    let body = try JSON.object(["query": .string(document), "variables": .object(variables)]).data()
    let result = try await send(try await request(endpoints.graphql, method: "POST", accept: "application/json", body: body))
    guard (200..<300).contains(result.status) else { throw writeFailure(result) }
    let response = try readGraphql(result.body)
    guard response.data[field].isObject else { throw GitHubError.api(response.warnings.first ?? String(localized: "GitHub did not do it.", bundle: .module)) }
  }

  private func writeFailure(_ result: HTTPResult) -> GitHubError {
    let plain = failure(result)
    // A rejected token, a rate limit, single sign-on and an outage keep their own wording.
    guard case .api = plain, let answer = try? JSON(data: result.body), let message = answer["message"].string else { return plain }
    let details = answer["errors"].array.compactMap { $0.string ?? $0["message"].string }
    return .api(([message] + details).joined(separator: ": "))
  }

  // MARK: GraphQL

  public func graphql(_ query: String, variables: [String: JSON] = [:]) async throws -> GraphqlResponse {
    let body = try JSON.object(["query": .string(query), "variables": .object(variables)]).data()
    for attempt in 1... {
      let outcome = try await graphqlAttempt(body, attempt: attempt)
      switch outcome {
      case .done(let response): return response
      case .retry(let wait, let error):
        if attempt >= Self.maxAttempts { throw error }
        onRetry?(String(localized: "\(error.message); retrying in \(Int(wait.rounded())) s", bundle: .module))
        await sleep(wait)
      }
    }
    fatalError("unreachable")
  }

  private enum Attempt {
    case done(GraphqlResponse)
    case retry(TimeInterval, GitHubError)
  }

  private func graphqlAttempt(_ body: Data, attempt: Int) async throws -> Attempt {
    let backoff = Self.baseBackoff * pow(2, Double(attempt - 1))
    let result: HTTPResult
    do {
      result = try await send(try await request(endpoints.graphql, method: "POST", accept: "application/json", body: body))
    } catch GitHubError.network(let text) {
      return .retry(backoff, .network(text))
    }
    switch result.status {
    case 200..<300: return .done(try readGraphql(result.body))
    case 401: throw GitHubError.rejected
    case 403, 429:
      let wait = rateLimitWait(headers: result.headers, now: now())
      if wait == nil && result.status == 403 { throw GitHubError.api(String(localized: "GitHub denied access (403)", bundle: .module)) }
      let error = GitHubError.rateLimited(retryAt: now().addingTimeInterval(wait ?? secondaryLimitWait))
      if (wait ?? secondaryLimitWait) > Self.maxWait { throw error }
      return .retry(wait ?? secondaryLimitWait, error)
    case 500...: return .retry(backoff, .network(String(localized: "GitHub is unavailable (\(result.status))", bundle: .module)))
    default: throw GitHubError.api(String(localized: "GitHub returned \(result.status)", bundle: .module))
    }
  }

  private func readGraphql(_ data: Data) throws -> GraphqlResponse {
    guard let body = try? JSON(data: data) else { throw GitHubError.api(String(localized: "GitHub returned an unreadable response", bundle: .module)) }
    let errors = body["errors"].array.filter(\.isObject)
    if errors.contains(where: { $0["type"].string == "RATE_LIMITED" }) {
      throw GitHubError.rateLimited(retryAt: now().addingTimeInterval(secondaryLimitWait))
    }
    func message(_ error: JSON) -> String { error["message"].string ?? String(localized: "Unknown GraphQL error", bundle: .module) }
    func isSaml(_ error: JSON) -> Bool {
      error["extensions"]["saml_failure"].bool == true || message(error).range(of: "\\bSAML\\b", options: [.regularExpression, .caseInsensitive]) != nil
    }
    let saml = errors.contains(where: isSaml)
    guard body["data"].isObject else {
      if saml { throw GitHubError.saml }
      throw GitHubError.api(errors.first.map(message) ?? String(localized: "GitHub returned no data", bundle: .module))
    }
    return GraphqlResponse(data: body["data"], warnings: errors.filter { !isSaml($0) }.map(message), samlBlocked: saml)
  }

  // MARK: REST

  // With `etag`, GitHub answers 304 when nothing changed since that version.
  public func restGet(_ url: URL, etag: String? = nil) async throws -> RestPage {
    let result = try await send(try await request(url, method: "GET", accept: "application/vnd.github+json", body: nil, etag: etag))
    if result.status == 304 { return RestPage(body: .null, headers: result.headers, next: nil, notModified: true) }
    guard (200..<300).contains(result.status) else { throw failure(result) }
    guard let body = try? JSON(data: result.body) else { throw GitHubError.api(String(localized: "GitHub returned an unreadable response", bundle: .module)) }
    return RestPage(body: body, headers: result.headers, next: nextLink(result.headers["link"]), notModified: false)
  }

  public func restSend(_ method: String, _ url: URL, body: JSON? = nil) async throws {
    let data = try body?.data()
    let result = try await send(try await request(url, method: method, accept: "application/vnd.github+json", body: data))
    guard (200..<300).contains(result.status) else { throw failure(result) }
  }

  // A write that GitHub answers with what it made. Sent once: a repeat after a lost answer would make it twice.
  public func restCreate(_ url: URL, body: JSON) async throws -> JSON {
    let result = try await send(try await request(url, method: "POST", accept: "application/vnd.github+json", body: try body.data()))
    guard (200..<300).contains(result.status) else { throw failure(result) }
    guard let answer = try? JSON(data: result.body) else { throw GitHubError.api(String(localized: "GitHub returned an unreadable response", bundle: .module)) }
    return answer
  }

  private func nextLink(_ header: String?) -> URL? {
    header?.split(separator: ",").compactMap { part -> URL? in
      guard part.contains("rel=\"next\""), let open = part.firstIndex(of: "<"), let close = part.firstIndex(of: ">"), open < close else { return nil }
      return URL(string: String(part[part.index(after: open)..<close]))
    }.first
  }
}
