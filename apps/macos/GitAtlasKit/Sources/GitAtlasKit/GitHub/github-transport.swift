import Foundation

public struct HTTPResult: Sendable {
  public var status: Int
  // Header names in lower case.
  public var headers: [String: String]
  public var body: Data

  public init(status: Int, headers: [String: String] = [:], body: Data = Data()) {
    self.status = status
    self.headers = headers
    self.body = body
  }
}

// One HTTP round trip. Tests and the local stand-in server go through the same protocol the real session does.
public protocol GitHubTransport: Sendable {
  func send(_ request: URLRequest) async throws -> HTTPResult
}

public struct URLSessionTransport: GitHubTransport {
  private let session: URLSession

  public init() {
    let configuration = URLSessionConfiguration.ephemeral
    configuration.timeoutIntervalForRequest = 30
    session = URLSession(configuration: configuration)
  }

  public func send(_ request: URLRequest) async throws -> HTTPResult {
    let (data, response) = try await session.data(for: request)
    guard let http = response as? HTTPURLResponse else { throw GitHubError.network(String(localized: "No HTTP response", bundle: .module)) }
    var headers: [String: String] = [:]
    for (key, value) in http.allHeaderFields { headers["\(key)".lowercased()] = "\(value)" }
    return HTTPResult(status: http.statusCode, headers: headers, body: data)
  }
}
