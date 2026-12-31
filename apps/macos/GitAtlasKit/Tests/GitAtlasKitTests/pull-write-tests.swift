import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct PullWriteTests {
  private func sent(_ transport: StubTransport) throws -> (method: String, path: String, body: JSON) {
    #expect(transport.requests.count == 1, "a write is made once")
    let request = try #require(transport.requests.first)
    return (request.httpMethod ?? "", request.url?.path ?? "", try JSON(data: try #require(request.httpBody)))
  }

  private func accepting(_ answer: String = "{}") -> StubTransport { StubTransport { _, _ in json(answer) } }

  @Test func aCommentGoesToTheIssueOfThePullRequest() async throws {
    let transport = accepting()
    try await addPullComment(makeClient(transport), repo: "acme/app", number: 7, text: "Looks right")
    let request = try sent(transport)
    #expect(request.method == "POST")
    #expect(request.path == "/repos/acme/app/issues/7/comments")
    #expect(request.body["body"].string == "Looks right")
  }

  @Test func nothingIsSentForAnEmptyTextOrAnOddRepository() async {
    let transport = accepting()
    let client = makeClient(transport)
    await #expect(throws: GitHubError.self) { try await addPullComment(client, repo: "acme/app", number: 7, text: "  \n ") }
    await #expect(throws: GitHubError.self) { try await addPullComment(client, repo: "acme/app", number: 7, text: String(repeating: "x", count: 65_537)) }
    for repo in ["acme", "acme/app/x", "../app", "acme/a b", "acme/app?x=1", "/app"] {
      await #expect(throws: GitHubError.self) { try await addPullComment(client, repo: repo, number: 7, text: "t") }
    }
    await #expect(throws: GitHubError.self) { try await addPullComment(client, repo: "acme/app", number: 0, text: "t") }
    await #expect(throws: GitHubError.self) { try await replyInThread(client, threadId: "x y", text: "t") }
    #expect(transport.requests.isEmpty)
  }

  @Test func aReviewNamesTheCommitThatWasLookedAt() async throws {
    let transport = accepting()
    try await submitReview(makeClient(transport), repo: "acme/app", number: 7, event: .approve, text: "  ", head: "abc123")
    let request = try sent(transport)
    #expect(request.path == "/repos/acme/app/pulls/7/reviews")
    #expect(request.body == .object(["event": .string("APPROVE"), "commit_id": .string("abc123")]))
    let empty = accepting()
    for event in [ReviewEvent.comment, .requestChanges] {
      await #expect(throws: GitHubError.self) { try await submitReview(makeClient(empty), repo: "acme/app", number: 7, event: event, text: "", head: "abc123") }
    }
    #expect(empty.requests.isEmpty)
  }

  @Test func aMergeIsPinnedToTheHeadAndKeepsItsMessage() async throws {
    let transport = accepting(#"{"merged":true}"#)
    try await mergePull(makeClient(transport), repo: "acme/app", number: 7, request: MergeRequest(method: .squash, title: " One change ", message: "why", head: "abc123"))
    let request = try sent(transport)
    #expect(request.method == "PUT")
    #expect(request.path == "/repos/acme/app/pulls/7/merge")
    #expect(request.body == .object(["merge_method": .string("squash"), "sha": .string("abc123"), "commit_title": .string("One change"), "commit_message": .string("why")]))

    let rebase = accepting(#"{"merged":true}"#)
    try await mergePull(makeClient(rebase), repo: "acme/app", number: 7, request: MergeRequest(method: .rebase, title: "ignored", head: "abc123"))
    #expect(try sent(rebase).body == .object(["merge_method": .string("rebase"), "sha": .string("abc123")]))
  }

  @Test func aMergeWithoutAHeadIsNotSent() async {
    let transport = accepting()
    await #expect(throws: GitHubError.self) { try await mergePull(makeClient(transport), repo: "acme/app", number: 7, request: MergeRequest(method: .merge, head: "")) }
    #expect(transport.requests.isEmpty)
  }

  @Test func aRefusalIsGitHubsOwnSentenceAndIsNotRepeated() async {
    for (answer, said) in [
      (json(#"{"message":"Pull Request is not mergeable"}"#, status: 405), "Pull Request is not mergeable"),
      (json(#"{"message":"Unprocessable Entity","errors":["Can not approve your own pull request"]}"#, status: 422), "Unprocessable Entity: Can not approve your own pull request"),
      (json(#"{"merged":false,"message":"Base branch was modified"}"#), "Base branch was modified"),
      (json("{}", status: 500), "GitHub is unavailable (500)"),
    ] {
      let transport = StubTransport { _, _ in answer }
      let error = await #expect(throws: GitHubError.self) { try await mergePull(makeClient(transport), repo: "acme/app", number: 7, request: MergeRequest(method: .merge, head: "abc")) }
      #expect(error?.message == said)
      #expect(transport.requests.count == 1)
    }
  }

  @Test func aMutationNeedsItsPayload() async throws {
    let done = accepting(#"{"data":{"resolveReviewThread":{"thread":{"id":"T"}}}}"#)
    try await resolveThread(makeClient(done), threadId: "PRRT_abc=", resolve: true)
    #expect(try sent(done).body["variables"]["id"].string == "PRRT_abc=")

    let refusal = accepting(#"{"data":{"addPullRequestReviewThreadReply":null},"errors":[{"message":"Resource not accessible"}]}"#)
    let error = await #expect(throws: GitHubError.self) { try await replyInThread(makeClient(refusal), threadId: "PRRT_abc", text: "yes") }
    #expect(error?.message == "Resource not accessible")
    #expect(refusal.requests.count == 1)

    let lost = StubTransport { _, _ in throw URLError(.timedOut) }
    await #expect(throws: GitHubError.self) { try await resolveThread(makeClient(lost), threadId: "PRRT_abc", resolve: false) }
    #expect(lost.requests.count == 1, "a lost answer is not sent again")
  }

  @Test func autoMergeIsTurnedOnWithTheHeadAndOff() async throws {
    let on = accepting(#"{"data":{"enablePullRequestAutoMerge":{"pullRequest":{"id":"P"}}}}"#)
    try await setAutoMerge(makeClient(on), nodeId: "PR_1", on: MergeRequest(method: .squash, head: "abc"))
    let variables = try sent(on).body["variables"]
    #expect(variables == .object(["id": .string("PR_1"), "method": .string("SQUASH"), "head": .string("abc")]))
    let off = accepting(#"{"data":{"disablePullRequestAutoMerge":{"pullRequest":{"id":"P"}}}}"#)
    try await setAutoMerge(makeClient(off), nodeId: "PR_1", on: nil)
    #expect(try sent(off).body["variables"] == .object(["id": .string("PR_1")]))
  }

  @Test func whatTheViewerMayDoIsReadAndWhatIsAbsentIsNotAllowed() throws {
    let full = try JSON(data: Data(#"""
    {"mergeCommitAllowed":false,"squashMergeAllowed":true,"rebaseMergeAllowed":true,"autoMergeAllowed":true,"viewerPermission":"WRITE",
     "pullRequest":{"id":"PR_1","state":"OPEN","isDraft":false,"title":"t","headRefOid":"abc","viewerDidAuthor":false,"viewerCanEnableAutoMerge":true,
      "autoMergeRequest":null,"reviewThreads":{"nodes":[{"id":"T1","viewerCanReply":true,"viewerCanResolve":true,"viewerCanUnresolve":false}]}}}
    """#.utf8))
    let actions = try #require(mapPullActions(full))
    #expect(actions.methods == [.squash, .rebase])
    #expect(actions.canMerge && actions.canEnableAutoMerge && !actions.canDisableAutoMerge)
    #expect(actions.reviewEvents == ReviewEvent.allCases)
    #expect(actions.threads["T1"] == .init(canReply: true, canResolve: true, canUnresolve: false))

    let bare = try #require(mapPullActions(.object(["pullRequest": .object(["id": .string("PR_1"), "state": .string("OPEN")])])))
    #expect(!bare.canMerge && !bare.canEnableAutoMerge && bare.threads.isEmpty)
    #expect(mapPullActions(.object([:])) == nil)

    var own = actions
    own.isOwn = true
    #expect(own.reviewEvents == [.comment])
    own.isOpen = false
    #expect(own.reviewEvents.isEmpty && !own.canMerge)
  }
}

@Suite struct PageActionTests {
  @Test func aLinkWithThePagesKeyIsReadBack() throws {
    let url = try #require(URL(string: pageActionURL(.resolve, id: "PRRT_a=b", key: "k1")))
    #expect(pageAction(from: url, key: "k1") == PageRequest(action: .resolve, id: "PRRT_a=b"))
    let react = try #require(URL(string: pageActionURL(.react, id: "IC_1", key: "k1", reaction: .thumbsUp)))
    #expect(pageAction(from: react, key: "k1") == PageRequest(action: .react, id: "IC_1", reaction: .thumbsUp))
  }

  @Test func aLinkWithoutThePagesKeyDoesNothing() throws {
    let url = try #require(URL(string: pageActionURL(.delete, id: "T", key: "k1")))
    #expect(pageAction(from: url, key: "k2") == nil)
    #expect(pageAction(from: url, key: "") == nil)
    for text in ["gitatlas-action://reply?id=T", "gitatlas-action://merge?id=T&key=k1", "https://reply?id=T&key=k1", "gitatlas-action://reply?key=k1",
                 "gitatlas-action://react?id=T&key=k1", "gitatlas-action://react?id=T&key=k1&content=PARTY"] {
      #expect(pageAction(from: try #require(URL(string: text)), key: "k1") == nil, "\(text)")
    }
  }
}
