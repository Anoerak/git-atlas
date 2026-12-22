import Foundation
import Testing
@testable import GitAtlasKit

struct UndoTests {
  @Test func undoingACommitKeepsItsChangesStaged() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    let first = try await repo.head()
    try await repo.commit("two")
    let plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.mode == .soft && plan.title == "Undo commit" && plan.hash == first)
    try await applyUndo(repo.git, plan: plan)
    #expect(try await repo.head() == first)
    #expect(try await readStatus(repo.git).staged.map(\.path) == ["two.txt"])
  }

  @Test func undoingAMergeOrAResetPutsTheBranchBackAndKeepsLocalChanges() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "base\n")
    try await repo.sh("checkout", "-q", "-b", "f")
    try await repo.commit("add f", file: "f.txt", text: "f\n")
    try await repo.sh("checkout", "-q", "main")
    try await repo.commit("main work", file: "m.txt", text: "m\n")
    let before = try await repo.head()
    try await repo.sh("merge", "-q", "--no-ff", "-m", "Merge f", "f")
    var plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.mode == .keep && plan.title == "Undo merge" && plan.hash == before)
    try await applyUndo(repo.git, plan: plan)
    #expect(try await repo.head() == before)
    #expect(!FileManager.default.fileExists(atPath: repo.path + "/f.txt"))

    try await repo.sh("reset", "-q", "--hard", "HEAD~1")
    plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.title == "Undo reset" && plan.hash == before)
    try await applyUndo(repo.git, plan: plan)
    #expect(try await repo.head() == before)
  }

  @Test func undoingACheckoutGoesBackToTheBranchOrDetachesWhenItIsGone() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("checkout", "-q", "-b", "x")
    var plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.mode == .checkout && plan.ref == "main" && plan.detail == "Switch back to main. Your commits do not change.")
    try await repo.sh("branch", "-q", "-D", "main")
    let note = try await applyUndo(repo.git, plan: plan)
    #expect(note == "main no longer exists, so HEAD is detached at \(shortHash(try await repo.head())).")
    #expect(await currentBranch(repo.git) == nil)

    try await repo.sh("checkout", "-q", "x")
    plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.ref == nil && plan.detail.hasPrefix("Switch back to "))
  }

  @Test func undoingAFinishedRebaseGoesBackToBeforeItStarted() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("checkout", "-q", "-b", "feature")
    try await repo.commit("feature work")
    let original = try await repo.head()
    try await repo.sh("checkout", "-q", "main")
    try await repo.commit("main moved")
    try await repo.sh("checkout", "-q", "feature")
    try await rebase(repo.git, onto: "main")
    let plan = try #require(await readReflog(repo.git).undo)
    #expect(plan.title == "Undo rebase" && plan.hash == original)
    try await applyUndo(repo.git, plan: plan)
    #expect(try await repo.head() == original)
  }

  @Test func theFirstEntryAStopOperationAndALocalChangeThatWouldBeLostAreSaidClearly() async throws {
    let first = try await FixtureRepo()
    try await first.commit("one")
    #expect(await readReflog(first.git).undoReason == "This is the first entry of the history, so there is nothing before it.")

    let busy = try await FixtureRepo.conflicting()
    _ = await refused { try await merge(busy.git, ref: "other") }
    let stopped = UndoPlan(mode: .keep, title: "Undo", detail: "", hash: try await busy.head(), ref: nil)
    #expect(await refused { try await applyUndo(busy.git, plan: stopped) } == "A merge is in progress. Finish or abort it first.")

    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "a.txt", text: "1\n")
    try await repo.commit("two", file: "a.txt", text: "2\n")
    try await repo.sh("reset", "-q", "--hard", "HEAD~1")
    try repo.write("a.txt", "dirty\n")
    let plan = try #require(await readReflog(repo.git).undo)
    let message = try #require(await refused { try await applyUndo(repo.git, plan: plan) })
    #expect(message.hasSuffix("Commit or stash your local changes, then try again."))
    #expect(try String(contentsOfFile: repo.path + "/a.txt", encoding: .utf8) == "dirty\n")
  }
}

struct RestoreTests {
  @Test func theBranchGoesBackToACommitTheReflogRemembersAndSaysWhatLeaves() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    let first = try await repo.head()
    try await repo.commit("two")
    try await repo.commit("three")
    let plan = try await planRestore(repo.git, hash: first)
    #expect(plan.branch == "main" && plan.leaving == 2)
    #expect(plan.detail.hasPrefix("2 commits leave main and stay in the reflog for a while."))
    #expect(Confirm.restore(plan).question == "Put main back to \(shortHash(first))?")
    try await restore(repo.git, hash: first)
    #expect(try await repo.head() == first)
  }

  @Test func aDetachedHeadOrAStoppedOperationCannotRestore() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("checkout", "-q", "--detach")
    #expect(await refused { _ = try await planRestore(repo.git, hash: try await repo.head()) } == "Check out a branch before restoring it.")
    let busy = try await FixtureRepo.conflicting()
    _ = await refused { try await merge(busy.git, ref: "other") }
    #expect(await refused { _ = try await planRestore(busy.git, hash: try await busy.head()) } == "A merge is in progress. Finish or abort it first.")
  }
}
