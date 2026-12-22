import Foundation
import Testing
@testable import GitAtlasKit

private let detailJSON = #"""
{"number":421,"title":"Add a limiter","url":"https://github.com/a/b/pull/421","state":"OPEN","isDraft":false,"createdAt":"2026-12-16T07:00:00Z",
 "headRefName":"feature/limiter","baseRefName":"main","additions":412,"deletions":38,"changedFiles":14,"reviewDecision":"REVIEW_REQUIRED","mergeable":"MERGEABLE",
 "author":{"login":"mira"},
 "reviewRequests":{"nodes":[{"requestedReviewer":{"__typename":"User","login":"priya-n","name":"Priya N."}},{"requestedReviewer":{"__typename":"User","login":"devon-t","name":""}},{"requestedReviewer":{"__typename":"Team","name":"core"}}]},
 "commits":{"nodes":[{"commit":{"statusCheckRollup":{"contexts":{"nodes":[
  {"__typename":"CheckRun","name":"build","status":"COMPLETED","conclusion":"SUCCESS","startedAt":"2026-12-16T08:56:40Z","completedAt":"2026-12-16T08:57:52Z"},
  {"__typename":"CheckRun","name":"lint","status":"COMPLETED","conclusion":"NEUTRAL","startedAt":"2026-12-16T08:56:40Z","completedAt":"2026-12-16T08:57:18Z"},
  {"__typename":"CheckRun","name":"unit","status":"IN_PROGRESS","conclusion":null,"startedAt":"2026-12-16T08:57:50Z","completedAt":null},
  {"__typename":"CheckRun","name":"e2e","status":"QUEUED","conclusion":null,"startedAt":null,"completedAt":null},
  {"__typename":"CheckRun","name":"scan","status":"COMPLETED","conclusion":"TIMED_OUT","startedAt":"2026-12-16T08:00:00Z","completedAt":"2026-12-16T08:30:00Z"},
  {"__typename":"StatusContext","context":"ci/legacy","state":"PENDING","createdAt":"2026-12-16T08:59:00Z"},
  {"__typename":"StatusContext","context":"ci/old","state":"ERROR","createdAt":"2026-12-16T08:00:00Z"},
  {"__typename":"Unknown"}
 ]}}}}]}}
"""#

@Suite struct PullRequestDetailTests {
  private let now = parseTimestamp("2026-12-16T09:00:00Z")!

  @Test func theDetailReadsFilesReviewersAndChecks() throws {
    let detail = try #require(mapPullRequestDetail(try JSON(data: Data(detailJSON.utf8)), repo: "a/b"))
    #expect(detail.state == .open && detail.reviewDecision == .required && detail.mergeable == .mergeable)
    #expect(detail.branch == "feature/limiter" && detail.base == "main" && detail.author == "mira")
    let sizes: [Int] = [detail.changedFiles, detail.additions, detail.deletions]
    #expect(sizes == [14, 412, 38])
    #expect(detail.requestedReviewers == ["Priya N.", "devon-t", "core"], "a name, else the login, else the team")
    #expect(detail.checks.map(\.name) == ["build", "lint", "unit", "e2e", "scan", "ci/legacy", "ci/old"])
    #expect(detail.checks.map(\.status) == [.passed, .passed, .running, .queued, .failed, .running, .failed])
  }

  @Test func durationsAreFinishedTimeRunningTimeOrNothing() throws {
    let detail = try #require(mapPullRequestDetail(try JSON(data: Data(detailJSON.utf8)), repo: "a/b"))
    #expect(detail.checks.map { $0.duration(now: now) } == ["1m 12s", "38s", "2m 10s", nil, "30m 0s", "1m 0s", nil])
  }

  @Test func mergedAndClosedAreTold() throws {
    for (word, state) in [("MERGED", PullRequestState.merged), ("CLOSED", .closed), ("OPEN", .open)] {
      let node = try JSON(data: Data(#"{"number":1,"url":"u","state":"\#(word)"}"#.utf8))
      #expect(mapPullRequestDetail(node, repo: "a/b")?.state == state)
    }
    #expect(mapPullRequestDetail(.null, repo: "a/b") == nil)
  }

  @Test func theDetailQueryAsksForTheRepositoryAndNumber() async throws {
    let transport = StubTransport { _, _ in json(#"{"data":{"repository":{"pullRequest":\#(detailJSON)}}}"#) }
    let detail = try await fetchPullRequestDetail(makeClient(transport), repo: "lumen/harbor", number: 421)
    #expect(detail?.number == 421)
    let body = try JSON(data: try #require(transport.requests.first?.httpBody))
    #expect(body["variables"]["owner"].string == "lumen" && body["variables"]["name"].string == "harbor" && body["variables"]["number"].int == 421)
    #expect(try await fetchPullRequestDetail(makeClient(transport), repo: "no-slash", number: 1) == nil)
  }
}

@Suite struct TokenTests {
  @Test func aClassicTokenReportsScopesExpiryAndOwner() async throws {
    let headers = ["x-oauth-scopes": "repo, read:org", "github-authentication-token-expiration": "2030-01-15 12:00:00 UTC"]
    let transport = StubTransport { _, _ in json(#"{"login":"mira","name":"Mira K"}"#, headers: headers) }
    let info = try await checkToken(makeClient(transport))
    #expect(info.login == "mira" && info.name == "Mira K" && info.scopes == ["repo", "read:org"])
    #expect(info.isClassic && !info.missingRepoScope && !info.ssoRequired)
    #expect(info.expires == Date(timeIntervalSince1970: 1_894_708_800))
  }

  @Test func aFineGrainedTokenHasNoScopesAndASamlHeaderIsFlagged() async throws {
    let transport = StubTransport { _, _ in json(#"{"login":"mira"}"#, headers: ["x-github-sso": "partial-results; organizations=1"]) }
    let info = try await checkToken(makeClient(transport))
    #expect(!info.isClassic && !info.missingRepoScope && info.ssoRequired && info.expires == nil)
  }

  @Test func aClassicTokenWithoutRepoIsTold() async throws {
    let transport = StubTransport { _, _ in json(#"{"login":"mira"}"#, headers: ["x-oauth-scopes": "read:org, workflow"]) }
    #expect(try await checkToken(makeClient(transport)).missingRepoScope)
  }

  @Test func theMemoryStoreKeepsOneTokenPerHost() throws {
    let store = MemoryTokenStore()
    try store.save("one", host: "github.com")
    try store.save("two", host: "acme.ghe.com")
    #expect(store.read(host: "github.com") == "one" && store.read(host: "acme.ghe.com") == "two")
    try store.delete(host: "github.com")
    #expect(store.read(host: "github.com") == nil && store.read(host: "acme.ghe.com") == "two")
  }

  @Test func theKeychainStoreSavesReplacesAndDeletes() throws {
    let store = KeychainTokenStore(service: "Git Atlas test \(UUID().uuidString)")
    defer { try? store.delete(host: "github.com") }
    do {
      try store.save("first", host: "github.com")
    } catch let error as KeychainError {
      Issue.record("the Keychain refused the test item (status \(error.status)); this test needs a user session with a login keychain")
      return
    }
    #expect(store.read(host: "github.com") == "first")
    try store.save("second", host: "github.com")
    #expect(store.read(host: "github.com") == "second")
    try store.delete(host: "github.com")
    #expect(store.read(host: "github.com") == nil)
    try store.delete(host: "github.com")
  }
}
