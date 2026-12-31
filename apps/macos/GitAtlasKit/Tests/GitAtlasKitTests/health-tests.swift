import Foundation
import Testing
@testable import GitAtlasKit

private let fixtureNow = Date(timeIntervalSince1970: 1_700_100_000)

private func branchOnMain(_ r: FixtureRepo, _ name: String, file: String, date: String? = nil) async throws {
  try await r.sh("checkout", "-q", "-b", name, "main")
  try r.write(file, "\(name)\n")
  try await r.sh("add", "-A")
  if let date {
    _ = try await r.git.run(["commit", "-q", "-m", name], env: ["GIT_AUTHOR_DATE": date, "GIT_COMMITTER_DATE": date])
  } else {
    try await r.sh("commit", "-q", "-m", name)
  }
  try await r.sh("checkout", "-q", "main")
}

// main with an origin; a merged branch, an open and a local-only one, one whose remote branch is gone, a stale one and a release branch.
private func health() async throws -> FixtureRepo {
  let r = try await FixtureRepo()
  try await r.commit("base", file: "a.txt", text: "base\n")
  _ = try await r.addOrigin()
  try await r.sh("branch", "-q", "-u", "origin/main", "main")
  try await branchOnMain(r, "feature/done", file: "done.txt")
  try await r.sh("merge", "-q", "--ff-only", "feature/done")
  try await r.sh("push", "-q", "origin", "main")
  try await branchOnMain(r, "feature/open", file: "open.txt")
  try await r.sh("push", "-q", "-u", "origin", "feature/open")
  try await branchOnMain(r, "feature/local", file: "local.txt")
  try await branchOnMain(r, "feature/gone", file: "gone.txt")
  try await r.sh("push", "-q", "-u", "origin", "feature/gone")
  try await r.sh("push", "-q", "origin", ":feature/gone")
  try await r.sh("fetch", "-q", "--prune", "origin")
  try await branchOnMain(r, "old/stale", file: "stale.txt", date: "1690000000 +0000")
  try await r.sh("branch", "release/1.0", "main")
  return r
}

private func named(_ data: HealthData, _ name: String) throws -> HealthBranch {
  try #require(data.branches.first { $0.name == name })
}

@Suite("Branch health")
struct HealthReadTests {
  @Test func eachBranchIsClassified() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    #expect(data.base == "origin/main")
    let done = try named(data, "feature/done")
    #expect(done.merged && !done.localOnly && done.protectedReason == nil)
    let open = try named(data, "feature/open")
    #expect(!open.merged && !open.localOnly && !open.gone && open.upstream == "origin/feature/open")
    #expect(open.ahead == 1 && open.behind == 0)
    let local = try named(data, "feature/local")
    #expect(local.localOnly && local.upstream == nil && local.ahead == 1)
    let gone = try named(data, "feature/gone")
    #expect(gone.gone && gone.localOnly && !gone.merged)
    let stale = try named(data, "old/stale")
    #expect(stale.stale && stale.localOnly)
    #expect(!open.stale && !local.stale)
    #expect(try named(data, "main").protectedReason == "Checked out here")
    #expect(try named(data, "release/1.0").protectedReason == "Release branch")
    #expect(!data.branches.contains { $0.name == "origin/HEAD" || $0.name.hasSuffix("/HEAD") })
  }

  @Test func remoteBranchesCarryTheirRemote() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let remote = try named(data, "origin/feature/open")
    #expect(remote.kind == .remote && remote.remote == "origin" && !remote.merged)
    #expect(try named(data, "origin/main").protectedReason == "Main branch")
    #expect(data.branches.filter { $0.kind == .remote }.map(\.name).sorted() == ["origin/feature/done", "origin/feature/open", "origin/main"].filter { name in data.branches.contains { $0.name == name } })
  }

  @Test func theChosenBaseWinsAndAnUnknownOneIsIgnored() async throws {
    let r = try await health()
    #expect(try await readHealth(r.git, wantedBase: "feature/open", now: fixtureNow).base == "feature/open")
    #expect(try await readHealth(r.git, wantedBase: "no-such-branch", now: fixtureNow).base == "origin/main")
    let bare = try await FixtureRepo()
    try await bare.commit("only", file: "x.txt", text: "x\n")
    try await bare.sh("branch", "-m", "trunk-like")
    let none = try await readHealth(bare.git, now: fixtureNow)
    #expect(none.base == nil && none.branches.allSatisfy { !$0.merged })
  }

  @Test func filtersCountAndOrderTheRows() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let local = data.branches.filter { $0.kind == .branch }
    let counts = countFilters(local)
    #expect(counts[.all] == local.count && counts[.gone] == 1 && counts[.stale] == 1)
    #expect(counts[.merged] == local.filter(\.merged).count && counts[.unmerged] == local.count - counts[.merged]!)
    let rows = visibleBranches(data.branches, HealthView())
    // Oldest first, the branches that cannot be deleted last.
    #expect(rows.first?.name == "old/stale")
    let firstLocked = rows.firstIndex { $0.protectedReason != nil }!
    #expect(rows[firstLocked...].allSatisfy { $0.protectedReason != nil })
    #expect(visibleBranches(data.branches, HealthView(filter: .gone)).map(\.name) == ["feature/gone"])
    #expect(visibleBranches(data.branches, HealthView(query: " OPEN ")).map(\.name) == ["feature/open"])
    let ticked = tickedBranches(data.branches, HealthView(filter: .gone), selected: ["refs/heads/feature/gone", "refs/heads/feature/open", "refs/heads/main"])
    #expect(ticked.map(\.name) == ["feature/gone"])
  }
}

@Suite("Branch health parity", .callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension"))
struct HealthParityTests {
  @Test func protectionMatchesTheExtension() throws {
    let cases: [(String, Bool, Bool, String?)] = [
      ("feature/x", true, false, nil), ("feature/x", false, true, nil), ("main", false, false, "main"), ("master", false, false, nil),
      ("release/2.0", false, false, nil), ("staging", false, false, nil), ("develop", false, false, "main"), ("feature/y", false, false, "feature/y"), ("prod-fix", false, false, nil),
    ]
    for (name, current, worktree, base) in cases {
      let theirs = try extensionCall("core/health/protect.ts", "protectedReason", [["name": name, "current": current, "otherWorktree": worktree, "baseName": base as Any? ?? NSNull()]]) as? String
      #expect(protectedReason(name: name, current: current, otherWorktree: worktree, baseName: base) == theirs, "\(name)")
    }
  }

  @Test func deleteQuestionMatchesTheExtension() throws {
    let sets: [([DeleteItem], String?)] = [
      ([DeleteItem(name: "a", hash: "1", remote: nil, unmerged: false)], "origin/main"),
      ([DeleteItem(name: "a", hash: "1", remote: nil, unmerged: true), DeleteItem(name: "b", hash: "2", remote: nil, unmerged: false)], nil),
      ([DeleteItem(name: "origin/a", hash: "1", remote: "origin", unmerged: true)], "origin/main"),
      ((1...10).map { DeleteItem(name: "origin/b\($0)", hash: "\($0)", remote: $0 < 4 ? "origin" : "upstream", unmerged: $0 % 2 == 0) }, "main"),
    ]
    for (items, base) in sets {
      let json = items.map { ["name": $0.name, "hash": $0.hash, "remote": $0.remote as Any? ?? NSNull(), "unmerged": $0.unmerged] }
      let theirs = try #require(extensionCall("core/health/confirm.ts", "deletePrompt", [json, base as Any? ?? NSNull()]) as? [String: String])
      let ours = deleteConfirmation(items, base: base)
      #expect(ours.question == theirs["message"] && ours.detail == theirs["detail"] && ours.action == theirs["label"])
    }
  }
}

@Suite("Branch health delete")
struct HealthDeleteTests {
  @Test func protectedBranchesBlockTheWholeRun() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let items = ["main", "release/1.0", "feature/done"].map { DeleteItem(try! named(data, $0)) }
    let blocked = try #require(await deletionBlocked(r.git, items, base: data.base))
    #expect(blocked == "Nothing was deleted. main: checked out here; release/1.0: release branch.")
    #expect(await deletionBlocked(r.git, [], base: nil) == "No branches are selected.")
    #expect(await deletionBlocked(r.git, [items[2]], base: data.base) == nil)
  }

  @Test func localBranchesGoAndTheMessageSaysHowToBringBackAnUnmergedOne() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let items = ["feature/done", "feature/local"].map { DeleteItem(try! named(data, $0)) }
    let result = await deleteBranches(r.git, items)
    #expect(result.ok && result.deleted.count == 2)
    #expect(result.message.hasPrefix("Deleted 2 branches. To bring one back: feature/local was at "))
    #expect(try await r.lines("branch", "--list", "feature/done", "feature/local") == [])
  }

  @Test func aBranchThatMovedSinceTheListWasReadIsKept() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let item = DeleteItem(try named(data, "feature/open"))
    try await r.sh("checkout", "-q", "feature/open")
    try await r.commit("later work", file: "later.txt", text: "later\n")
    try await r.sh("checkout", "-q", "main")
    let result = await deleteBranches(r.git, [item, DeleteItem(try named(data, "feature/done"))])
    #expect(!result.ok && result.deleted.map(\.name) == ["feature/done"])
    #expect(result.skipped == ["feature/open: it has new commits since the list was read"])
    #expect(result.message.hasPrefix("Deleted 1 of 2. feature/open: it has new commits since the list was read."))
    #expect(try await r.lines("branch", "--list", "feature/open").count == 1)
  }

  @Test func aRemoteBranchIsDeletedOnTheRemote() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    let remote = DeleteItem(try named(data, "origin/feature/open"))
    #expect(remote.remote == "origin")
    let result = await deleteBranches(r.git, [remote])
    #expect(result.ok && result.message == "Deleted 1 branch.")
    #expect(try await r.sh("ls-remote", "--heads", "origin", "feature/open").isEmpty)
  }

  @Test func theFirstFailedRemoteEndsTheRunButLocalBranchesStillGo() async throws {
    let r = try await health()
    let data = try await readHealth(r.git, now: fixtureNow)
    var broken = DeleteItem(try named(data, "origin/feature/open"))
    try await r.sh("remote", "set-url", "origin", "/nonexistent/path.git")
    broken.hash = (try? await r.rev("refs/remotes/origin/feature/open")) ?? broken.hash
    let items = [broken, DeleteItem(try named(data, "feature/done"))]
    let result = await deleteBranches(r.git, items)
    #expect(result.deleted.map(\.name) == ["feature/done"])
    #expect(result.skipped.count == 1 && result.skipped[0].hasPrefix("origin/feature/open: "))
  }
}
