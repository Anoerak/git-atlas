import Foundation
import Testing
@testable import GitAtlasKit

private func expectSame(_ ours: GraphData, _ theirs: GraphData, _ label: String) {
  #expect(ours.rows.count == theirs.rows.count, "\(label): row count")
  for (i, (a, b)) in zip(ours.rows, theirs.rows).enumerated() { #expect(a == b, "\(label): row \(i) \(a.subject)") }
  #expect(ours.laneCount == theirs.laneCount, "\(label): lane count")
  #expect(ours.hasMore == theirs.hasMore && ours.headHash == theirs.headHash && ours.headName == theirs.headName, "\(label): head and paging")
}

private func expectSame(_ ours: StatusData, _ theirs: StatusData, _ label: String) {
  switch (ours.fetchedAt, theirs.fetchedAt) {
  case let (a?, b?): #expect(abs(a - b) < 2, "\(label): fetch time")
  case (nil, nil): break
  default: Issue.record("\(label): fetch time present on one side only")
  }
  var a = ours, b = theirs
  a.fetchedAt = nil
  b.fetchedAt = nil
  #expect(a == b, "\(label): status")
}

private let filters: [(String, GraphFilter, Int)] = [
  ("default", GraphFilter(), 100),
  ("limit 4", GraphFilter(), 4),
  ("first parent", GraphFilter(firstParent: true), 100),
  ("nothing extra", GraphFilter(remotes: false, tags: false, stashes: false), 100),
  ("feature only", GraphFilter(branches: .only(["feature"])), 100),
]

// The rows and the status equal what the VS Code extension computes for the same repository.
@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the git-atlas extension next to this project"))
struct ExtensionParityTests {
  @Test func theBusyRepositoryUnderEveryFilter() async throws {
    let repo = try await Scenario.busy()
    for (label, filter, limit) in filters {
      let theirs = try ExtensionDump.run(repo, filter: filter, limit: limit)
      expectSame(try await readGraph(repo.git, filter: filter, limit: limit), theirs.graph, label)
      expectSame(try await readStatus(repo.git), theirs.status, label)
    }
  }

  @Test(arguments: [OperationKind.merge, .rebase, .cherryPick, .revert])
  func aRepositoryStoppedInAnOperation(kind: OperationKind) async throws {
    let repo = try await Scenario.conflict(kind)
    let theirs = try ExtensionDump.run(repo, filter: GraphFilter(), limit: 100)
    expectSame(try await readGraph(repo.git, filter: GraphFilter(), limit: 100), theirs.graph, kind.rawValue)
    expectSame(try await readStatus(repo.git), theirs.status, kind.rawValue)
  }

  @Test func anUnbornRepositoryAndADetachedHead() async throws {
    let unborn = try await FixtureRepo()
    try unborn.write("x.txt", "x\n")
    let detached = try await FixtureRepo()
    try await detached.commit("first")
    try await detached.commit("second")
    try await detached.sh("checkout", "-q", "--detach", "HEAD~1")
    for (label, repo) in [("unborn", unborn), ("detached", detached)] {
      let theirs = try ExtensionDump.run(repo, filter: GraphFilter(), limit: 100)
      expectSame(try await readGraph(repo.git, filter: GraphFilter(), limit: 100), theirs.graph, label)
      expectSame(try await readStatus(repo.git), theirs.status, label)
    }
  }
}

// Opt in with GIT_ATLAS_PARITY_REPO=<path>: the same comparison on a repository of your own, read only.
@Suite(.callsNode, .enabled(if: ExtensionDump.available && ProcessInfo.processInfo.environment["GIT_ATLAS_PARITY_REPO"] != nil, "set GIT_ATLAS_PARITY_REPO to a repository"))
struct RealRepositoryParityTests {
  @Test func theRowsAndStatusEqualTheExtensions() async throws {
    let path = try #require(ProcessInfo.processInfo.environment["GIT_ATLAS_PARITY_REPO"])
    for (label, filter, limit) in [("default", GraphFilter(), 1000), ("first parent", GraphFilter(firstParent: true), 1000)] {
      let theirs = try ExtensionDump.run(path: path, env: [:], filter: filter, limit: limit)
      expectSame(try await readGraph(GitRunner(cwd: path), filter: filter, limit: limit), theirs.graph, label)
      expectSame(try await readStatus(GitRunner(cwd: path)), theirs.status, label)
    }
  }
}
