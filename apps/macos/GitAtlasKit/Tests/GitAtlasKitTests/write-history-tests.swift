import Foundation
import Testing
@testable import GitAtlasKit

private func parents(_ repo: FixtureRepo, _ ref: String = "HEAD") async throws -> Int {
  try await repo.git.run(["rev-list", "--parents", "-n", "1", ref]).split(separator: " ").count - 1
}

// main has base and a merge of a branch that adds f.txt, so there is a real merge commit to pick or revert.
private func merged() async throws -> (repo: FixtureRepo, merge: String, base: String) {
  let repo = try await FixtureRepo()
  try await repo.commit("base", file: "a.txt", text: "base\n")
  let base = try await repo.head()
  try await repo.sh("checkout", "-q", "-b", "f")
  try await repo.commit("add f", file: "f.txt", text: "f\n")
  try await repo.sh("checkout", "-q", "main")
  try await repo.commit("main work", file: "m.txt", text: "m\n")
  try await repo.sh("merge", "-q", "--no-ff", "-m", "Merge f", "f")
  return (repo, try await repo.head(), base)
}

struct MergeTests {
  @Test func aMergeFastForwardsWhenItCanAndCanBeForcedToMakeACommit() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("checkout", "-q", "-b", "feature")
    try await repo.commit("feature work")
    let tip = try await repo.head()
    try await repo.sh("checkout", "-q", "main")
    try await merge(repo.git, ref: "feature")
    #expect(try await repo.head() == tip)
    #expect(try await parents(repo) == 1)

    try await repo.sh("reset", "-q", "--hard", "HEAD~1")
    try await merge(repo.git, ref: "feature", mode: .noFastForward)
    #expect(try await parents(repo) == 2)
  }

  @Test func aConflictStopsTheMergeAndSaysSoInsteadOfShowingGitsText() async throws {
    let repo = try await FixtureRepo.conflicting()
    let message = await refused { try await merge(repo.git, ref: "other") }
    #expect(message == "Merge stopped on conflicts. Resolve them in the Changes tab, then continue or abort.")
    #expect(await readOperation(repo.git) == .merge)
    try await abortOperation(repo.git, kind: .merge)
    #expect(await readOperation(repo.git) == nil)
  }

  @Test func aDetachedHeadCannotMerge() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("checkout", "-q", "--detach")
    #expect(await refused { try await merge(repo.git, ref: "main") } == "Check out a branch before merging.")
  }
}

struct RebaseTests {
  @Test func theBranchIsReplayedOnTopOfTheNewBase() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("checkout", "-q", "-b", "feature")
    try await repo.commit("feature work")
    try await repo.sh("checkout", "-q", "main")
    try await repo.commit("main moved")
    try await repo.sh("checkout", "-q", "feature")
    try await rebase(repo.git, onto: "main")
    #expect(try await repo.lines("log", "--format=%s") == ["feature work", "main moved", "base"])
  }

  @Test func aConflictStopsTheRebaseAndItCanBeAborted() async throws {
    let repo = try await FixtureRepo.conflicting()
    try await repo.sh("checkout", "-q", "other")
    let before = try await repo.head()
    let message = await refused { try await rebase(repo.git, onto: "main") }
    #expect(message == "Rebase stopped on conflicts. Resolve them in the Changes tab, then continue or abort.")
    #expect(await readOperation(repo.git) == .rebase)
    try await abortOperation(repo.git, kind: .rebase)
    #expect(try await repo.head() == before)
  }
}

struct PickAndRevertTests {
  @Test func aCommitIsCopiedOntoTheCurrentBranch() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("checkout", "-q", "-b", "topic")
    try await repo.commit("topic fix", file: "fix.txt", text: "fix\n")
    let picked = try await repo.head()
    try await repo.sh("checkout", "-q", "main")
    try await cherryPick(repo.git, hash: picked, isMerge: false)
    #expect(try await repo.lines("log", "--format=%s").first == "topic fix")
    #expect(FileManager.default.fileExists(atPath: repo.path + "/fix.txt"))
  }

  @Test func aMergeCommitIsPickedAndRevertedAgainstItsFirstParent() async throws {
    let (repo, merge, base) = try await merged()
    let message = await refused { try await cherryPick(repo.git, hash: merge, isMerge: false) }
    #expect(message != nil)
    #expect(await readOperation(repo.git) == nil)

    try await repo.sh("checkout", "-q", "-b", "elsewhere", base)
    try await cherryPick(repo.git, hash: merge, isMerge: true)
    #expect(FileManager.default.fileExists(atPath: repo.path + "/f.txt"))

    try await repo.sh("checkout", "-q", "main")
    try await revert(repo.git, hash: merge, isMerge: true)
    #expect(!FileManager.default.fileExists(atPath: repo.path + "/f.txt"))
    #expect(try await repo.lines("log", "--format=%s").first?.hasPrefix("Revert") == true)
  }

  @Test func aConflictingPickStopsAndSaysSo() async throws {
    let repo = try await FixtureRepo.conflicting()
    let message = await refused { try await cherryPick(repo.git, hash: try await repo.rev("other"), isMerge: false) }
    #expect(message == "Cherry-pick stopped on conflicts. Resolve them in the Changes tab, then continue or abort.")
    #expect(await readOperation(repo.git) == .cherryPick)
  }
}

struct ResetTests {
  private func threeCommits() async throws -> (FixtureRepo, String) {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "a.txt", text: "one\n")
    let first = try await repo.head()
    try await repo.commit("two", file: "a.txt", text: "two\n")
    try await repo.commit("three", file: "a.txt", text: "three\n")
    return (repo, first)
  }

  @Test func softKeepsTheChangesStagedMixedUnstagesThemAndHardThrowsThemAway() async throws {
    var (repo, first) = try await threeCommits()
    try await reset(repo.git, hash: first, mode: .soft)
    var status = try await readStatus(repo.git)
    #expect(try await repo.head() == first && status.staged.map(\.path) == ["a.txt"])

    (repo, first) = try await threeCommits()
    try await reset(repo.git, hash: first, mode: .mixed)
    status = try await readStatus(repo.git)
    #expect(status.staged.isEmpty && status.changed.map(\.path) == ["a.txt"])

    (repo, first) = try await threeCommits()
    try await reset(repo.git, hash: first, mode: .hard)
    status = try await readStatus(repo.git)
    #expect(status.staged.isEmpty && status.changed.isEmpty)
    #expect(try String(contentsOfFile: repo.path + "/a.txt", encoding: .utf8) == "one\n")
  }

  @Test func aDetachedHeadCannotBeReset() async throws {
    let (repo, first) = try await threeCommits()
    try await repo.sh("checkout", "-q", "--detach")
    #expect(await refused { try await reset(repo.git, hash: first, mode: .hard) } == "Check out a branch before resetting.")
  }
}

struct ConfirmationTextTests {
  @Test func aFullHashIsShownShortAndTheDetailsMatchTheExtension() throws {
    let hash = String(repeating: "ab", count: 20)
    #expect(Confirm.rebase(branch: "feat", onto: hash).question == "Rebase feat onto abababa?")
    #expect(Confirm.rebase(branch: "feat", onto: "main").question == "Rebase feat onto main?")
    #expect(Confirm.revert(hash, isMerge: false).detail == "A new commit that undoes it is created.")
    #expect(Confirm.revert(hash, isMerge: true).detail == "This is a merge commit, so it is reverted relative to its first parent.")
    #expect(Confirm.cherryPick(hash, isMerge: false).detail == nil)
    #expect(Confirm.hardReset(branch: "main", hash: hash).action == "Hard reset")
    #expect(Confirm.deleteTag("v1").detail == "Only the local tag is deleted. A copy on a remote stays there.")
    #expect(Confirm.dropStash("stash@{0}").question == "Drop stash@{0}?")
  }
}
