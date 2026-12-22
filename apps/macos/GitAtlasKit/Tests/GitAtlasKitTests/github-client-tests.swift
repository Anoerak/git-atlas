import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct GitHubClientTests {
  @Test func everyRequestCarriesTheTokenAndNoOtherCredential() async throws {
    let transport = StubTransport { _, _ in json(#"{"data":{"ok":true}}"#) }
    _ = try await makeClient(transport).graphql("query { viewer { login } }")
    let request = try #require(transport.requests.first)
    #expect(request.value(forHTTPHeaderField: "Authorization") == "bearer test-token")
    #expect(request.value(forHTTPHeaderField: "User-Agent") == "git-atlas-macos")
    #expect(request.url?.absoluteString == "https://api.github.com/graphql")
    #expect(request.httpMethod == "POST")
  }

  @Test func noTokenMeansNoRequest() async {
    let transport = StubTransport { _, _ in json("{}") }
    await #expect(throws: GitHubError.notSignedIn) { try await makeClient(transport, token: nil).graphql("query { x }") }
    await #expect(throws: GitHubError.notSignedIn) { try await makeClient(transport, token: nil).restGet(URL(string: "https://api.github.com/user")!) }
    #expect(transport.requests.isEmpty)
  }

  @Test func aRejectedTokenIsNotRetried() async {
    let transport = StubTransport { _, _ in json("{}", status: 401) }
    await #expect(throws: GitHubError.rejected) { try await makeClient(transport).graphql("query { x }") }
    #expect(transport.requests.count == 1)
  }

  @Test func serverErrorsAreRetriedWithGrowingWaits() async throws {
    let transport = StubTransport { _, call in call < 3 ? json("", status: 502) : json(#"{"data":{"n":1}}"#) }
    let waits = Waits()
    let response = try await makeClient(transport, waits: waits).graphql("query { x }")
    #expect(response.data["n"].int == 1)
    #expect(waits.all == [1, 2])
  }

  @Test func theThirdFailureEndsTheRetries() async {
    let transport = StubTransport { _, _ in json("", status: 503) }
    await #expect(throws: GitHubError.network("GitHub is unavailable (503)")) { try await makeClient(transport).graphql("query { x }") }
    #expect(transport.requests.count == 3)
  }

  @Test func aShortRateLimitWaitIsHonouredALongOneIsReported() async throws {
    let short = StubTransport { _, call in call == 1 ? json("", status: 403, headers: ["retry-after": "2"]) : json(#"{"data":{"n":1}}"#) }
    let waits = Waits()
    _ = try await makeClient(short, waits: waits).graphql("query { x }")
    #expect(waits.all == [2])

    let long = StubTransport { _, _ in json("", status: 429, headers: ["retry-after": "120"]) }
    await #expect(throws: GitHubError.rateLimited(retryAt: testNow.addingTimeInterval(120))) { try await makeClient(long).graphql("query { x }") }
    #expect(long.requests.count == 1)

    let denied = StubTransport { _, _ in json("", status: 403) }
    await #expect(throws: GitHubError.api("GitHub denied access (403)")) { try await makeClient(denied).graphql("query { x }") }
  }

  @Test func theResetTimeOfAnExhaustedLimitSetsTheWait() async {
    let reset = String(Int(testNow.timeIntervalSince1970) + 500)
    let transport = StubTransport { _, _ in json("", status: 403, headers: ["x-ratelimit-remaining": "0", "x-ratelimit-reset": reset]) }
    await #expect(throws: GitHubError.rateLimited(retryAt: testNow.addingTimeInterval(500))) { try await makeClient(transport).graphql("query { x }") }
  }

  @Test func graphqlErrorsWithDataBecomeWarningsAndSamlIsFlagged() async throws {
    let body = #"{"data":{"a":1},"errors":[{"message":"Could not resolve to a Repository"},{"message":"Resource protected by organization SAML enforcement"}]}"#
    let response = try await makeClient(StubTransport { _, _ in json(body) }).graphql("query { x }")
    #expect(response.warnings == ["Could not resolve to a Repository"])
    #expect(response.samlBlocked)
  }

  @Test func graphqlWithoutDataThrows() async {
    let saml = #"{"errors":[{"message":"x","extensions":{"saml_failure":true}}]}"#
    await #expect(throws: GitHubError.saml) { try await makeClient(StubTransport { _, _ in json(saml) }).graphql("query { x }") }
    await #expect(throws: GitHubError.api("Bad credentials")) { try await makeClient(StubTransport { _, _ in json(#"{"errors":[{"message":"Bad credentials"}]}"#) }).graphql("query { x }") }
    await #expect(throws: GitHubError.api("GitHub returned an unreadable response")) { try await makeClient(StubTransport { _, _ in json("<html>") }).graphql("query { x }") }
    let limited = #"{"errors":[{"type":"RATE_LIMITED","message":"slow down"}]}"#
    await #expect(throws: GitHubError.rateLimited(retryAt: testNow.addingTimeInterval(60))) { try await makeClient(StubTransport { _, _ in json(limited) }).graphql("query { x }") }
  }

  @Test func aNetworkFailureIsRetriedAndReported() async throws {
    let waits = Waits()
    let transport = StubTransport { _, call in
      if call < 2 { throw URLError(.notConnectedToInternet) }
      return json(#"{"data":{"n":1}}"#)
    }
    final class Notes: @unchecked Sendable { var lines: [String] = [] }
    let notes = Notes()
    _ = try await makeClient(transport, waits: waits, retries: { notes.lines.append($0) }).graphql("query { x }")
    #expect(waits.all == [1])
    #expect(notes.lines.count == 1 && notes.lines[0].hasPrefix("Network error:") && notes.lines[0].hasSuffix("retrying in 1 s"))
  }

  @Test func restFailuresAreTold() async {
    func code(_ status: Int, _ headers: [String: String] = [:], _ body: String = "") async -> GitHubError? {
      let transport = StubTransport { _, _ in json(body, status: status, headers: headers) }
      do { _ = try await makeClient(transport).restGet(URL(string: "https://api.github.com/user")!); return nil } catch { return error as? GitHubError }
    }
    #expect(await code(401) == .rejected)
    #expect(await code(403, ["x-github-sso": "required; url=https://example.invalid"]) == .saml)
    #expect(await code(403, [:], "Resource protected by organization SAML enforcement") == .saml)
    #expect(await code(500) == .network("GitHub is unavailable (500)"))
    #expect(await code(404) == .api("GitHub returned 404"))
  }

  @Test func anEtagTurnsAnUnchangedAnswerIntoNotModified() async throws {
    let transport = StubTransport { request, _ in
      request.value(forHTTPHeaderField: "If-None-Match") == "\"v1\"" ? json("", status: 304, headers: ["x-poll-interval": "90"]) : json("[]", headers: ["etag": "\"v1\""])
    }
    let client = makeClient(transport)
    let url = URL(string: "https://api.github.com/notifications")!
    #expect(try await client.restGet(url).notModified == false)
    #expect(try await client.restGet(url, etag: "\"v1\"").notModified)
  }

  @Test func restWritesUseTheRightVerbAndBody() async throws {
    let transport = StubTransport { _, _ in json("", status: 205) }
    let client = makeClient(transport)
    try await markNotificationRead(client, id: "12/3")
    try await markNotificationDone(client, id: "99")
    try await markAllNotificationsRead(client, now: testNow)
    try await muteNotificationThread(client, id: "5")
    let calls = transport.requests.map { "\($0.httpMethod ?? "") \($0.url?.path(percentEncoded: true) ?? "")" }
    #expect(calls == ["PATCH /notifications/threads/12%2F3", "DELETE /notifications/threads/99", "PUT /notifications", "PUT /notifications/threads/5/subscription"])
    let body = try JSON(data: try #require(transport.requests[2].httpBody))
    #expect(body["last_read_at"].string.flatMap(parseTimestamp) == testNow)
    #expect(try JSON(data: try #require(transport.requests[3].httpBody))["ignored"].bool == true)
  }

  @Test func theTenantAndServerEndpointsAreUsed() async throws {
    let seen = StubTransport { _, _ in json(#"{"login":"someone"}"#) }
    _ = try await checkToken(makeClient(seen, host: "https://Acme.GHE.com/"))
    #expect(seen.requests.first?.url?.absoluteString == "https://api.acme.ghe.com/user")
    let server = StubTransport { _, _ in json(#"{"login":"someone"}"#) }
    _ = try await checkToken(makeClient(server, host: "git.corp.example"))
    #expect(server.requests.first?.url?.absoluteString == "https://git.corp.example/api/v3/user")
  }
}
