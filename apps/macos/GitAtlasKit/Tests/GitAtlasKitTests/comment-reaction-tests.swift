import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct CommentAndAssigneeTests {
  private func sent(_ transport: StubTransport) throws -> (method: String, path: String, body: JSON) {
    let request = try #require(transport.requests.first)
    #expect(transport.requests.count == 1, "a write is made once")
    let body = request.httpBody.flatMap { try? JSON(data: $0) } ?? .null
    return (request.httpMethod ?? "", request.url?.path ?? "", body)
  }

  private func payload(_ name: String) -> StubTransport { StubTransport { _, _ in json(#"{"data":{"\#(name)":{"clientMutationId":null}}}"#) } }

  @Test func aCommentOnTheDiffIsChangedByItsOwnCalls() async throws {
    let cases: [(Bool, String, String)] = [(false, "updateIssueComment", "deleteIssueComment"), (true, "updatePullRequestReviewComment", "deletePullRequestReviewComment")]
    for (inThread, edit, delete) in cases {
      let editing = payload(edit)
      try await editComment(makeClient(editing), id: "C_1", inThread: inThread, text: "New words")
      let edited = try sent(editing).body
      #expect(edited["query"].string?.contains(edit) == true && edited["variables"] == .object(["id": .string("C_1"), "body": .string("New words")]))
      let deleting = payload(delete)
      try await deleteComment(makeClient(deleting), id: "C_1", inThread: inThread)
      #expect(try sent(deleting).body["query"].string?.contains(delete) == true)
    }
  }

  @Test func aReactionIsGivenAndTakenBack() async throws {
    for (on, name) in [(true, "addReaction"), (false, "removeReaction")] {
      let transport = payload(name)
      try await setReaction(makeClient(transport), subjectId: "C_1", kind: .hooray, on: on)
      let body = try sent(transport).body
      #expect(body["query"].string?.contains(name) == true && body["variables"] == .object(["id": .string("C_1"), "content": .string("HOORAY")]))
    }
  }

  @Test func assigneesAreTakenOffAndAnEmptyCommentIsNotSent() async throws {
    let transport = StubTransport { _, _ in json("{}") }
    try await removeAssignees(makeClient(transport), repo: "acme/app", number: 7, logins: ["priya"])
    let request = try sent(transport)
    #expect(request.method == "DELETE" && request.path == "/repos/acme/app/issues/7/assignees" && request.body == .object(["assignees": .array([.string("priya")])]))
    let silent = StubTransport { _, _ in json("{}") }
    await #expect(throws: GitHubError.self) { try await editComment(makeClient(silent), id: "C_1", inThread: false, text: "  \n") }
    #expect(silent.requests.isEmpty)
  }

  @Test func whatMayBeDoneToEachCommentIsReadAndThePageOffersOnlyThat() throws {
    let actions = try #require(mapPullActions(try JSON(data: Data(#"""
    {"assignableUsers":{"nodes":[{"login":"mira-k"}]},"milestones":{"nodes":[{"number":3,"title":"1.0"},{"title":"no number"}]},
     "pullRequest":{"id":"PR_1","state":"OPEN","viewerCanReact":false,"assignees":{"nodes":[{"login":"mira-k"}]},"milestone":{"number":2,"title":"old"},
       "reactionGroups":[{"content":"THUMBS_UP","viewerHasReacted":false,"reactors":{"totalCount":2}},{"content":"EYES","viewerHasReacted":false,"reactors":{"totalCount":0}}],
       "comments":{"nodes":[{"id":"IC_1","body":"mine","viewerCanUpdate":true,"viewerCanDelete":true,"viewerCanReact":true,
         "reactionGroups":[{"content":"HEART","viewerHasReacted":true,"reactors":{"totalCount":1}}]}]},
       "reviewThreads":{"nodes":[{"id":"T1","comments":{"nodes":[{"id":"RC_1","body":"theirs"}]}}]}}}
    """#.utf8))))
    #expect(actions.assignees == ["mira-k"] && actions.assignable == ["mira-k"])
    #expect(actions.milestone == .init(number: 2, title: "old") && actions.milestones == [.init(number: 3, title: "1.0")])
    #expect(actions.reactions == [Reaction(kind: .thumbsUp, count: 2, mine: false)])
    #expect(actions.comments["IC_1"]?.inThread == false && actions.comments["RC_1"]?.inThread == true)
    #expect(actions.comments["RC_1"]?.canUpdate == false && actions.comments["RC_1"]?.canDelete == false)

    var input = PullPageInput(conversation: try #require(mapPullConversation(try JSON(data: Data(#"""
    {"number":1,"comments":{"totalCount":1,"nodes":[{"id":"IC_1","bodyHTML":"<p>mine</p>"}]},
     "reviewThreads":{"totalCount":1,"nodes":[{"id":"T1","path":"a","comments":{"nodes":[{"id":"RC_1","bodyHTML":"<p>theirs</p>"}]}}]}}
    """#.utf8)), repo: "a/b")), checks: [], reviewDecision: .none, mergeable: .unknown, dark: true) { $0 }
    input.actions = actions
    let readOnly = pullPageHTML(input)
    #expect(!readOnly.contains("gitatlas-action:"), "no key, no links")
    #expect(readOnly.contains("\u{1F44D} 2"))

    input.actionKey = "k1"
    let html = pullPageHTML(input)
    #expect(html.contains("gitatlas-action://edit?id=IC_1") && html.contains("gitatlas-action://delete?id=IC_1"))
    #expect(!html.contains("edit?id=RC_1") && !html.contains("delete?id=RC_1"))
    #expect(html.contains("gitatlas-action://unreact?id=IC_1&amp;key=k1&amp;content=HEART"), "their own reaction is taken back by pressing it")
    #expect(!html.contains("react?id=PR_1"), "the count shows, but the person may not react here")
    #expect(html.components(separatedBy: "<details").count == 2, "a picker only where reacting is allowed")
  }
}
