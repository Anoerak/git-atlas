import Foundation
import Testing
@testable import GitAtlasKit

struct ReadStatusTests {
  @Test(arguments: [OperationKind.merge, .rebase, .cherryPick, .revert])
  func aStopInEachOperationIsRecognisedWithItsConflict(kind: OperationKind) async throws {
    let repo = try await Scenario.conflict(kind)
    let status = try await readStatus(repo.git)
    #expect(status.operation == kind)
    #expect(status.conflicted.map(\.path) == ["c.txt"])
    #expect(status.conflicted.first?.status == .X)
    #expect((status.rebase != nil) == (kind == .rebase))
  }

  @Test func aRebaseThatStoppedKnowsWhereItStands() async throws {
    let repo = try await Scenario.conflict(.rebase)
    let rebase = try #require(try await readStatus(repo.git).rebase)
    #expect(rebase.step == 1)
    #expect(rebase.total == 2)
    #expect(rebase.branch == "other")
    #expect(rebase.onto == "main")
    #expect(rebase.reason == .conflict)
    #expect(rebase.stoppedSubject == "other change")
    #expect(rebase.stoppedHash?.count == 40)
    #expect(!rebase.autostash)
  }

  @Test func aCleanRepositoryHasNoOperationAndNoChanges() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("only", file: "a.txt", text: "one\n")
    let status = try await readStatus(repo.git)
    #expect(status.operation == nil)
    #expect(status.rebase == nil)
    #expect(status.branch == "main")
    #expect(status.headHash?.count == 40)
    #expect(status.staged.isEmpty && status.changed.isEmpty && status.untracked.isEmpty && status.conflicted.isEmpty)
    #expect(status.fetchedAt == nil)
  }

  @Test func theBusyRepositoryReportsBranchTrackingChangesAndStats() async throws {
    let repo = try await Scenario.busy()
    let status = try await readStatus(repo.git)
    #expect(status.branch == "main")
    #expect(status.upstream == "origin/main")
    #expect(status.ahead == 2)
    #expect(status.behind == 1)
    #expect(status.staged.contains { $0.status == .R && $0.path == "renamed.txt" && $0.oldPath == "feature-one.txt" })
    #expect(status.staged.contains { $0.status == .A && $0.path == "new.txt" && $0.additions == 1 })
    let modified = try #require(status.changed.first { $0.path == "a.txt" })
    #expect(modified.status == .M)
    #expect(modified.additions == 2 && modified.deletions == 1)
    #expect(status.untracked.map(\.path) == ["loose file.txt"])
    #expect(status.fetchedAt != nil)
  }

  @Test func aDetachedHeadHasNoBranch() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("only")
    try await repo.sh("checkout", "-q", "--detach")
    let status = try await readStatus(repo.git)
    #expect(status.branch == nil)
    #expect(status.headHash != nil)
  }
}
