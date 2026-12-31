import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct PullProjectsTests {
  private func entry(_ id: String, _ title: String, closed: Bool = false, mine: Bool = true) -> String {
    #"{"id":"\#(id)","title":"\#(title)","closed":\#(closed),"viewerCanUpdate":\#(mine)}"#
  }

  private var repository: String {
    """
    {"projectsV2":{"nodes":[\(entry("P_1", "Roadmap")),\(entry("P_2", "Old", closed: true)),\(entry("P_3", "Read only", mine: false))]},
     "owner":{"projectsV2":{"nodes":[\(entry("P_1", "Roadmap")),\(entry("P_4", "Backlog")),\(entry("P_5", "Taken"))]}},
     "pullRequest":{"id":"PR_1","projectItems":{"nodes":[
       {"id":"I_1","project":\(entry("P_5", "Taken")),"fieldValueByName":{"name":"In progress"}},
       {"id":"I_2","project":\(entry("P_6", "Archived", closed: true, mine: false)),"fieldValueByName":null},
       {"id":"","project":\(entry("P_7", "No id"))}]}}}
    """
  }

  @Test func theOfferLeavesOutWhatCannotBeUsed() async throws {
    let body = #"{"data":{"repository":"# + repository + "}}"
    let transport = StubTransport { _, _ in json(body) }
    let found = try await fetchPullProjects(makeClient(transport), repo: "a/b", number: 1)
    #expect(found.contentId == "PR_1")
    #expect(found.items.map(\.project.title) == ["Taken", "Archived"] && found.items.map(\.status) == ["In progress", nil])
    #expect(found.offered.map(\.title) == ["Roadmap", "Backlog"], "linked first; no duplicate, closed, read only or already in")
  }

  @Test func aRefusedReadIsAnErrorAndNotAnEmptyList() async {
    let transport = StubTransport { _, _ in
      json(#"{"data":{"repository":{"pullRequest":{"id":"PR_1"}}},"errors":[{"message":"Your token has not been granted the required scopes"}]}"#)
    }
    await #expect(throws: GitHubError.api("Your token has not been granted the required scopes")) {
      try await fetchPullProjects(makeClient(transport), repo: "a/b", number: 1)
    }
    #expect(looksLikeMissingScope("Resource not accessible by personal access token"))
    #expect(!looksLikeMissingScope("Could not resolve to a Repository with the name 'o/x'."))
  }

  @Test func aRefusedChangeIsNamedAndTheRestStillGo() async {
    let transport = StubTransport { _, attempt in
      attempt == 1 ? json(#"{"data":{"addProjectV2ItemById":null},"errors":[{"message":"No."}]}"#) : json(#"{"data":{"deleteProjectV2Item":{"deletedItemId":"I_1"}}}"#)
    }
    let changes: [ProjectChange] = [.add(projectId: "P_1", title: "Roadmap"), .remove(projectId: "P_5", itemId: "I_1", title: "Taken")]
    await #expect(throws: GitHubError.api("Roadmap: No.")) { try await changeProjects(makeClient(transport), contentId: "PR_1", changes: changes) }
    #expect(transport.requests.count == 2)
  }
}
