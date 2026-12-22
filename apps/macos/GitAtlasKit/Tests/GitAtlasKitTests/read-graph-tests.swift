import Foundation
import Testing
@testable import GitAtlasKit

struct ReadGraphTests {
  @Test func theBusyRepositoryShowsTheUncommittedRowTheMergeTheTagsAndTheStash() async throws {
    let repo = try await Scenario.busy()
    let data = try await readGraph(repo.git, filter: GraphFilter(), limit: 100)
    let wip = try #require(data.rows.first)
    #expect(wip.hash == wipHash)
    #expect(wip.wip == WipSummary(staged: 2, changed: 1, untracked: 1))
    #expect(data.headName == "main")
    #expect(!data.hasMore)

    let merge = try #require(data.rows.first { $0.subject == "Merge feature" })
    #expect(merge.lane.merge && merge.parents.count == 2)
    #expect(merge.badges.contains { $0.label == "v2" && $0.kind == .tag })
    let root = try #require(data.rows.first { $0.subject == "root" })
    #expect(root.badges.map(\.label).sorted() == ["old", "origin/old", "v1"])
    let stashed = try #require(data.rows.first { $0.subject == "local only" })
    #expect(stashed.badges.contains { $0.kind == .stash && $0.label == "stash@{0}" })
    let tip = try #require(data.rows.first { $0.subject == "after the stash" })
    #expect(tip.badges.first?.kind == .head && tip.badges.first?.label == "main")
    #expect(data.rows.dropFirst().allSatisfy { $0.avatar == "b5fc85e55755f9e0d030a10ab4429b6b2944855f9a0d60077fe832becbc41d72" })
  }

  @Test func theLimitTellsWhetherMoreHistoryExists() async throws {
    let repo = try await Scenario.busy()
    let data = try await readGraph(repo.git, filter: GraphFilter(), limit: 3)
    #expect(data.rows.count == 4)
    #expect(data.hasMore)
  }

  @Test func listedBranchesAndTheSwitchesNarrowTheGraph() async throws {
    let repo = try await Scenario.busy()
    let feature = try await readGraph(repo.git, filter: GraphFilter(branches: .only(["feature"])), limit: 100)
    #expect(feature.rows.dropFirst().map(\.subject) == ["feature two", "feature one", "root"])
    let bare = try await readGraph(repo.git, filter: GraphFilter(remotes: false, tags: false, stashes: false), limit: 100)
    // Remote badges stay on commits the log still reaches; tags and stashes are what the switches remove.
    #expect(!bare.rows.contains { $0.badges.contains { [.tag, .stash].contains($0.kind) } })
  }

  @Test func aRepositoryWithoutCommitsHasNoRowsUntilAFileAppears() async throws {
    let repo = try await FixtureRepo()
    let empty = try await readGraph(repo.git, filter: GraphFilter(), limit: 10)
    #expect(empty.rows.isEmpty && empty.headHash == nil && empty.headName == "main")
    try repo.write("new.txt", "x\n")
    let dirty = try await readGraph(repo.git, filter: GraphFilter(), limit: 10)
    #expect(dirty.rows.map(\.hash) == [wipHash])
  }

  @Test func aDetachedHeadGetsABadgeOnItsCommit() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("first")
    try await repo.commit("second")
    try await repo.sh("checkout", "-q", "--detach", "HEAD~1")
    let data = try await readGraph(repo.git, filter: GraphFilter(), limit: 10)
    #expect(data.headName == nil)
    #expect(data.rows.first { $0.subject == "first" }?.badges.first?.label == "HEAD")
  }
}
