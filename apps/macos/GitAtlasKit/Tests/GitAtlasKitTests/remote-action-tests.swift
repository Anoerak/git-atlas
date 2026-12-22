import Foundation
import Testing
@testable import GitAtlasKit

// A repository with a bare origin that main tracks, and a second clone of origin standing in for a colleague.
private struct Remote {
  let repo: FixtureRepo
  let origin: String
  let other: String

  static func make() async throws -> Remote {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "base\n")
    let origin = try await repo.addOrigin()
    try await repo.sh("branch", "-q", "-u", "origin/main", "main")
    let other = (repo.root as NSString).appendingPathComponent("other")
    try await repo.sh("clone", "-q", origin, other)
    return Remote(repo: repo, origin: origin, other: other)
  }

  func colleagueCommits(_ message: String, file: String? = nil, text: String? = nil) async throws {
    try await repo.commit(message, file: file, text: text, in: other)
    try await repo.sh("push", "-q", "origin", "main", in: other)
  }

  func originTip() async throws -> String {
    try await repo.sh("rev-parse", "main", in: origin).trimmingCharacters(in: .whitespacesAndNewlines)
  }
}

struct PullTests {
  @Test func fastForwardsToTheUpstream() async throws {
    let remote = try await Remote.make()
    try await remote.colleagueCommits("their work")
    #expect(try await pull(remote.repo.git) == .done)
    #expect(try await remote.repo.head() == remote.originTip())
  }

  @Test func refusesWithoutABranchOrAnUpstream() async throws {
    let remote = try await Remote.make()
    try await remote.repo.sh("checkout", "-q", "--detach")
    #expect(await refused { _ = try await pull(remote.repo.git) } == "Check out a branch before pulling.")
    try await remote.repo.sh("checkout", "-q", "-b", "lonely")
    #expect(await refused { _ = try await pull(remote.repo.git) } == "lonely has no upstream branch, so there is nothing to pull. Push it first to publish it.")
  }

  @Test func divergedHistoryAsksHowToCombineAndThenMerges() async throws {
    let remote = try await Remote.make()
    try await remote.colleagueCommits("their work")
    try await remote.repo.commit("my work")
    #expect(try await pull(remote.repo.git) == .diverged)
    // Nothing moved while it waited for the answer.
    #expect(try await remote.repo.lines("log", "--format=%s", "-1") == ["my work"])
    try await combineWithUpstream(remote.repo.git, how: .merge)
    #expect(try await remote.repo.lines("log", "--merges", "--format=%s") .count == 1)
    #expect(try await remote.repo.lines("rev-list", "--parents", "-1", "HEAD").first?.split(separator: " ").count == 3)
  }

  @Test func divergedHistoryCanBeRebasedInstead() async throws {
    let remote = try await Remote.make()
    try await remote.colleagueCommits("their work")
    try await remote.repo.commit("my work")
    #expect(try await pull(remote.repo.git) == .diverged)
    try await combineWithUpstream(remote.repo.git, how: .rebase)
    #expect(try await remote.repo.lines("log", "--format=%s") == ["my work", "their work", "base"])
  }

  @Test func conflictsAreReportedAndLeaveTheOperationInProgress() async throws {
    let remote = try await Remote.make()
    try await remote.colleagueCommits("their change", file: "a.txt", text: "theirs\n")
    try await remote.repo.commit("my change", file: "a.txt", text: "mine\n")
    #expect(try await pull(remote.repo.git) == .diverged)
    let message = await refused { try await combineWithUpstream(remote.repo.git, how: .merge) }
    #expect(message == "Pull stopped on conflicts. Resolve them in the Changes tab, then continue or abort.")
    #expect(await readOperation(remote.repo.git) == .merge)
  }
}

struct PushTests {
  @Test func pushesToTheUpstream() async throws {
    let remote = try await Remote.make()
    try await remote.repo.commit("my work")
    #expect(try await push(remote.repo.git) == .done)
    #expect(try await remote.repo.head() == remote.originTip())
  }

  @Test func refusesWithoutABranch() async throws {
    let remote = try await Remote.make()
    try await remote.repo.sh("checkout", "-q", "--detach")
    #expect(await refused { _ = try await push(remote.repo.git) } == "Check out a branch before pushing.")
  }

  @Test func aRejectedPushTellsToPullFirst() async throws {
    let remote = try await Remote.make()
    try await remote.colleagueCommits("their work")
    try await remote.repo.commit("my work")
    #expect(await refused { _ = try await push(remote.repo.git) } == "The remote has commits you do not have. Pull first, then push again.")
  }

  @Test func aRewrittenBranchNeedsAForcePush() async throws {
    let remote = try await Remote.make()
    try await remote.repo.commit("my work")
    #expect(try await push(remote.repo.git) == .done)
    try await remote.repo.sh("commit", "-q", "--amend", "-m", "my reworded work")
    #expect(try await push(remote.repo.git) == .rewritten)
    try await forcePushWithLease(remote.repo.git)
    #expect(try await remote.repo.head() == remote.originTip())
  }

  @Test func theLeaseRefusesWhenSomebodyPushedInBetween() async throws {
    let remote = try await Remote.make()
    try await remote.repo.commit("my work")
    _ = try await push(remote.repo.git)
    try await remote.repo.sh("pull", "-q", "origin", "main", in: remote.other)
    try await remote.repo.sh("commit", "-q", "--amend", "-m", "my reworded work")
    // A colleague adds a commit on top of the old tip after my last fetch.
    try await remote.colleagueCommits("their later work")
    #expect(await refused { try await forcePushWithLease(remote.repo.git) } == "Somebody else pushed to origin since your last fetch, so the force push was refused. Fetch, look at what changed, then push again.")
    #expect(try await remote.repo.sh("log", "--format=%s", "-1", "main", in: remote.origin).trimmingCharacters(in: .whitespacesAndNewlines) == "their later work")
  }

  @Test func forcePushNeedsAnUpstream() async throws {
    let remote = try await Remote.make()
    try await remote.repo.sh("checkout", "-q", "-b", "lonely")
    #expect(await refused { try await forcePushWithLease(remote.repo.git) } == "lonely has no upstream branch to force push to.")
  }

  @Test func publishesABranchToTheOnlyRemote() async throws {
    let remote = try await Remote.make()
    try await remote.repo.sh("checkout", "-q", "-b", "topic")
    try await remote.repo.commit("topic work")
    #expect(try await push(remote.repo.git) == .done)
    #expect(await upstreamOf(remote.repo.git) == "origin/topic")
  }

  @Test func severalRemotesAskWhichOne() async throws {
    let remote = try await Remote.make()
    _ = try await remote.repo.addOrigin("backup")
    try await remote.repo.sh("checkout", "-q", "-b", "topic")
    try await remote.repo.commit("topic work")
    #expect(try await push(remote.repo.git) == .needsRemote(["backup", "origin"]))
    try await publish(remote.repo.git, remote: "backup")
    #expect(await upstreamOf(remote.repo.git) == "backup/topic")
  }

  @Test func noRemoteIsSaidPlainly() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    #expect(await refused { _ = try await push(repo.git) } == "This repository has no remote.")
  }
}
