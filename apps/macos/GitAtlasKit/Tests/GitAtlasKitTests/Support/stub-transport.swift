import Foundation
@testable import GitAtlasKit

// A transport that answers from a closure and remembers what it was asked, so the client's rules can be tested without a network.
final class StubTransport: GitHubTransport, @unchecked Sendable {
  private let lock = NSLock()
  private var seen: [URLRequest] = []
  private let handler: @Sendable (URLRequest, Int) throws -> HTTPResult

  init(_ handler: @escaping @Sendable (URLRequest, Int) throws -> HTTPResult) { self.handler = handler }

  var requests: [URLRequest] { lock.withLock { seen } }

  func send(_ request: URLRequest) async throws -> HTTPResult {
    let index = lock.withLock { () -> Int in
      seen.append(request)
      return seen.count
    }
    return try handler(request, index)
  }
}

final class Waits: @unchecked Sendable {
  private let lock = NSLock()
  private var values: [TimeInterval] = []
  var all: [TimeInterval] { lock.withLock { values } }
  func add(_ seconds: TimeInterval) { lock.withLock { values.append(seconds) } }
}

func json(_ text: String, status: Int = 200, headers: [String: String] = [:]) -> HTTPResult {
  HTTPResult(status: status, headers: headers, body: Data(text.utf8))
}

let testNow = Date(timeIntervalSince1970: 1_800_000_000)

func makeClient(_ transport: StubTransport, token: String? = "test-token", waits: Waits = Waits(), host: String = "github.com", retries: (@Sendable (String) -> Void)? = nil) -> GitHubClient {
  GitHubClient(endpoints: GitHubEndpoints(host: host), transport: transport, token: { token }, now: { testNow }, sleep: { waits.add($0) }, onRetry: retries)
}
