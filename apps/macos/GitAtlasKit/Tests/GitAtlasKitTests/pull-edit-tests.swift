import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct PullEditTests {
  private func sent(_ transport: StubTransport) throws -> (method: String, path: String, body: JSON) {
    let request = try #require(transport.requests.first)
    #expect(transport.requests.count == 1, "a write is made once")
    let body = request.httpBody.flatMap { try? JSON(data: $0) } ?? .null
    return (request.httpMethod ?? "", request.url.map { URLComponents(url: $0, resolvingAgainstBaseURL: false)?.percentEncodedPath ?? "" } ?? "", body)
  }

  private func accepting() -> StubTransport { StubTransport { _, _ in json("{}") } }

  @Test func onlyWhatChangedIsSent() async throws {
    let transport = accepting()
    try await editPull(makeClient(transport), repo: "acme/app", number: 7, edit: PullEdit(title: " New ", body: ""))
    let request = try sent(transport)
    #expect(request.method == "PATCH" && request.path == "/repos/acme/app/pulls/7")
    #expect(request.body == .object(["title": .string("New"), "body": .string("")]))
    let closing = accepting()
    try await editPull(makeClient(closing), repo: "acme/app", number: 7, edit: PullEdit(open: false))
    #expect(try sent(closing).body == .object(["state": .string("closed")]))
  }

  @Test func aLabelIsEscapedIntoOnePieceOfTheAddress() async throws {
    let transport = accepting()
    try await removeLabel(makeClient(transport), repo: "acme/app", number: 7, label: "area/ui ?#")
    let request = try sent(transport)
    #expect(request.method == "DELETE" && request.path == "/repos/acme/app/issues/7/labels/area%2Fui%20%3F%23")
    #expect(request.body == .null)
  }

  @Test func reviewersAreAskedAndTakenBack() async throws {
    let asking = accepting()
    try await requestReviewers(makeClient(asking), repo: "acme/app", number: 7, logins: ["mira-k", "mira-k", "priya"])
    let asked = try sent(asking)
    #expect(asked.method == "POST" && asked.path == "/repos/acme/app/pulls/7/requested_reviewers")
    #expect(asked.body == .object(["reviewers": .array([.string("mira-k"), .string("priya")])]))
    let taking = accepting()
    try await removeReviewers(makeClient(taking), repo: "acme/app", number: 7, logins: ["priya"])
    #expect(try sent(taking).method == "DELETE")
  }

  @Test func draftIsTurnedOnAndOffByItsOwnMutation() async throws {
    for (draft, name) in [(true, "convertPullRequestToDraft"), (false, "markPullRequestReadyForReview")] {
      let transport = StubTransport { _, _ in json(#"{"data":{"\#(name)":{"pullRequest":{"id":"P"}}}}"#) }
      try await setDraft(makeClient(transport), nodeId: "PR_1", draft: draft)
      let body = try sent(transport).body
      #expect(body["query"].string?.contains(name) == true && body["variables"] == .object(["id": .string("PR_1")]))
    }
  }

  @Test func nothingIsSentForNoChangeOrOddNames() async {
    let transport = accepting()
    let client = makeClient(transport)
    await #expect(throws: GitHubError.self) { try await editPull(client, repo: "acme/app", number: 7, edit: PullEdit()) }
    await #expect(throws: GitHubError.self) { try await editPull(client, repo: "acme/app", number: 7, edit: PullEdit(title: "  ")) }
    await #expect(throws: GitHubError.self) { try await removeLabel(client, repo: "acme/app", number: 7, label: " ") }
    await #expect(throws: GitHubError.self) { try await requestReviewers(client, repo: "acme/app", number: 7, logins: []) }
    await #expect(throws: GitHubError.self) { try await setDraft(client, nodeId: "x y", draft: true) }
    #expect(transport.requests.isEmpty)
  }

  @Test func whatMayBeEditedComesFromGitHubAndNothingIsAllowedByDefault() throws {
    let full = try JSON(data: Data(#"""
    {"viewerPermission":"TRIAGE","labels":{"nodes":[{"name":"bug","color":"d73a4a","description":"Broken"}]},
     "pullRequest":{"id":"PR_1","state":"OPEN","viewerCanUpdate":true,"labels":{"nodes":[{"name":"bug"}]},
       "reviewRequests":{"nodes":[{"requestedReviewer":{"login":"mira-k"}},{"requestedReviewer":{}}]}}}
    """#.utf8))
    let actions = try #require(mapPullActions(full))
    #expect(actions.canChangeState && actions.canEditLabels && !actions.canEditReviewers)
    #expect(actions.labels == ["bug"] && actions.repoLabels.map(\.name) == ["bug"] && actions.reviewers == ["mira-k"])
    let merged = try #require(mapPullActions(.object(["viewerPermission": .string("ADMIN"), "pullRequest": .object(["id": .string("PR_2"), "state": .string("MERGED"), "viewerCanUpdate": .bool(true)])])))
    #expect(!merged.canChangeState && !merged.canEditLabels && !merged.canEditReviewers)
    let bare = try #require(mapPullActions(.object(["pullRequest": .object(["id": .string("PR_3")])])))
    #expect(!bare.canUpdate && !bare.canTriage && bare.labels.isEmpty && bare.reviewers.isEmpty)
  }
}
