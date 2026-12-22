import Foundation
import Testing
@testable import GitAtlasKit

private func node(_ number: Int, repo: String = "acme/app", title: String = "t") -> String {
  #"{"__typename":"PullRequest","number":\#(number),"title":"\#(title)","url":"https://github.com/\#(repo)/pull/\#(number)","updatedAt":"2026-12-15T10:00:00Z","repository":{"nameWithOwner":"\#(repo)"}}"#
}

private func page(_ nodes: [String], next: String? = nil) -> HTTPResult {
  let info = next.map { #"{"hasNextPage":true,"endCursor":"\#($0)"}"# } ?? #"{"hasNextPage":false,"endCursor":null}"#
  return json(#"{"data":{"search":{"pageInfo":\#(info),"nodes":[\#(nodes.joined(separator: ","))]}}}"#)
}

private func variables(_ request: URLRequest) -> (query: String, after: String?) {
  let body = (try? JSON(data: request.httpBody ?? Data())) ?? .null
  return (body["variables"]["q"].string ?? "", body["variables"]["after"].string)
}

@Suite struct FetchPullRequestsTests {
  @Test func pagesAreFollowedAndDuplicatesAcrossQueriesDropped() async throws {
    let transport = StubTransport { request, _ in
      let (query, after) = variables(request)
      guard query.contains("author:@me") else { return page([node(7)]) }
      return after == nil ? page([node(1), node(2)], next: "c1") : page([node(2), node(3)])
    }
    let result = try await fetchPullRequests(makeClient(transport), scope: FetchScope(search: SearchScope(repos: ["acme/app"])))
    #expect(result.mine.map(\.number) == [1, 2, 3])
    #expect(result.review.map(\.number) == [7])
    #expect(transport.requests.count == 3)
  }

  @Test func sixRepositoriesAndTwoOrganisationsMakeEightQueries() async throws {
    let transport = StubTransport { _, _ in page([]) }
    let scope = SearchScope(repos: (1...6).map { "acme/r\($0)" }, orgs: ["acme", "beta"])
    _ = try await fetchPullRequests(makeClient(transport), scope: FetchScope(search: scope))
    let queries = transport.requests.map { variables($0).query }
    #expect(queries.count == 8)
    #expect(queries.contains { $0.contains("repo:acme/r1 repo:acme/r2 repo:acme/r3 repo:acme/r4 repo:acme/r5") && $0.contains("author:@me") })
    #expect(queries.contains { $0.hasSuffix("repo:acme/r6") && $0.contains("review-requested:@me") })
    #expect(queries.contains { $0.hasSuffix("org:beta archived:false") })
  }

  @Test func excludedRepositoriesAreDroppedAndProblemsCollected() async throws {
    let body = #"{"data":{"search":{"pageInfo":{"hasNextPage":false,"endCursor":null},"nodes":[\#(node(1, repo: "acme/keep")),\#(node(2, repo: "skip/me"))]}},"errors":[{"message":"warning one"},{"message":"SAML enforcement"}]}"#
    let transport = StubTransport { _, _ in json(body) }
    let result = try await fetchPullRequests(makeClient(transport), scope: FetchScope(excludePatterns: ["skip/*"]))
    #expect(result.mine.map(\.repo) == ["acme/keep"])
    #expect(result.warnings == ["warning one"], "the same warning from several queries is told once, and SAML is not a warning")
    #expect(result.samlBlocked)
  }

  @Test func aMissingSearchResultIsAnError() async {
    let transport = StubTransport { _, _ in json(#"{"data":{"other":1}}"#) }
    await #expect(throws: GitHubError.api("Unexpected response: missing search result")) { try await fetchPullRequests(makeClient(transport), scope: FetchScope()) }
  }

  @Test func queriesRunAFewAtATimeAndKeepTheirOrder() async throws {
    let numbers = Array(1...9)
    let results = try await mapConcurrently(numbers, limit: 4) { value -> Int in
      try await Task.sleep(for: .milliseconds(Int.random(in: 1...15)))
      return value * 2
    }
    #expect(results == numbers.map { $0 * 2 })
  }
}

private func thread(_ id: Int, unread: Bool = true) -> String {
  #"{"id":"\#(id)","unread":\#(unread),"reason":"mention","updated_at":"2026-12-15T10:00:00Z","subject":{"title":"t","url":"https://api.github.com/repos/a/b/issues/\#(id)","type":"Issue"},"repository":{"full_name":"a/b","html_url":"https://github.com/a/b"}}"#
}

@Suite struct PollNotificationsTests {
  @Test func pagesAreFollowedAndTheFirstEtagIsKept() async throws {
    let transport = StubTransport { request, _ in
      if request.url?.query?.contains("page=2") == true { return json("[\(thread(3))]") }
      return json("[\(thread(1)),\(thread(2))]", headers: ["etag": "W/\"abc\"", "x-poll-interval": "45", "link": "<https://api.github.com/notifications?page=2>; rel=\"next\", <https://api.github.com/notifications?page=9>; rel=\"last\""])
    }
    let poll = try await pollNotifications(makeClient(transport))
    guard case .updated(let items, let etag, let interval) = poll else { Issue.record("expected an update"); return }
    #expect(items.map(\.id) == ["1", "2", "3"])
    #expect(etag == "W/\"abc\"" && interval == 45)
    #expect(transport.requests.first?.url?.query == "all=true&is_done=false&per_page=50")
  }

  @Test func anUnchangedInboxCostsOneRequest() async throws {
    let transport = StubTransport { request, _ in
      request.value(forHTTPHeaderField: "If-None-Match") == "W/\"abc\"" ? json("", status: 304, headers: ["x-poll-interval": "60"]) : json("[]")
    }
    let poll = try await pollNotifications(makeClient(transport), etag: "W/\"abc\"")
    #expect(poll == .unchanged(interval: 60))
    #expect(transport.requests.count == 1)
  }

  @Test func theInboxStopsAfterSixPages() async throws {
    let transport = StubTransport { _, _ in json("[\(thread(1))]", headers: ["link": "<https://api.github.com/notifications?page=2>; rel=\"next\""]) }
    _ = try await pollNotifications(makeClient(transport))
    #expect(transport.requests.count == 6)
  }
}
