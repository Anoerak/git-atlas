import Foundation
import Testing
@testable import GitAtlasKit

struct CheckoutTests {
  @Test func aBranchIsSwitchedAndATagOrACommitIsDetached() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("tag", "v1")
    try await repo.sh("branch", "topic")
    try await repo.commit("two")
    let tip = try await repo.head()

    try await checkout(repo.git, ref: "topic", kind: .branch)
    #expect(await currentBranch(repo.git) == "topic")
    try await checkout(repo.git, ref: "v1", kind: .tag)
    #expect(await currentBranch(repo.git) == nil)
    #expect(try await repo.head() == (try await repo.rev("v1")))
    try await checkout(repo.git, ref: tip, kind: .commit)
    let detachedAt = try await repo.head()
    #expect(await currentBranch(repo.git) == nil)
    #expect(detachedAt == tip)
  }

  @Test func aRemoteBranchBecomesATrackingBranchOrSwitchesToTheExistingOne() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    let origin = try await repo.addOrigin()
    let other = (repo.root as NSString).appendingPathComponent("other")
    try await repo.sh("clone", "-q", origin, other)
    try await repo.sh("checkout", "-q", "-b", "release", in: other)
    try await repo.commit("release work", in: other)
    try await repo.sh("push", "-q", "origin", "release", in: other)
    try await repo.sh("fetch", "-q", "origin")

    try await checkout(repo.git, ref: "origin/release", kind: .remote)
    #expect(await currentBranch(repo.git) == "release")
    #expect(try await repo.git.run(["config", "branch.release.remote"]).trimmingCharacters(in: .whitespacesAndNewlines) == "origin")
    try await checkout(repo.git, ref: "main", kind: .branch)
    try await checkout(repo.git, ref: "origin/release", kind: .remote)
    #expect(await currentBranch(repo.git) == "release")
    #expect(await refused { try await checkout(repo.git, ref: "nowhere/x", kind: .remote) } == "nowhere/x is not a remote branch.")
  }

  @Test func aRemoteNameWithASlashIsStillTheRemote() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("branch", "extra")
    _ = try await repo.addOrigin("team/origin")
    try await repo.sh("branch", "-q", "-D", "extra")
    try await repo.sh("fetch", "-q", "team/origin")
    try await checkout(repo.git, ref: "team/origin/extra", kind: .remote)
    #expect(await currentBranch(repo.git) == "extra")
    #expect(try await repo.git.run(["config", "branch.extra.remote"]).trimmingCharacters(in: .whitespacesAndNewlines) == "team/origin")
  }
}

struct BranchTests {
  @Test func namesAreCheckedBeforeAnythingIsCreated() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    #expect(await branchNameError(repo.git, "  ") == "Enter a name.")
    #expect(await branchNameError(repo.git, "bad name") == "\"bad name\" is not a valid branch name.")
    #expect(await branchNameError(repo.git, "feature/ok") == nil)
    #expect(await tagNameError(repo.git, "v 1") == "\"v 1\" is not a valid tag name.")
    #expect(await tagNameError(repo.git, "v1.0") == nil)
  }

  @Test func aBranchIsCreatedFromARefCheckedOutRenamedAndDeleted() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    let first = try await repo.head()
    try await repo.commit("two")
    try await createBranch(repo.git, name: " fix ", from: first)
    let created = try await repo.head()
    #expect(await currentBranch(repo.git) == "fix")
    #expect(created == first)
    try await renameBranch(repo.git, from: "fix", to: "fix-2")
    #expect(await currentBranch(repo.git) == "fix-2")
    try await checkout(repo.git, ref: "main", kind: .branch)
    #expect(try await deleteBranch(repo.git, name: "fix-2") == .deleted)
    #expect(try await repo.lines("branch", "--list", "fix-2").isEmpty)
  }

  @Test func aBranchWithCommitsNothingElseHasNeedsAForce() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("checkout", "-q", "-b", "lonely")
    try await repo.commit("only here")
    try await repo.sh("checkout", "-q", "main")
    #expect(try await deleteBranch(repo.git, name: "lonely") == .notFullyMerged)
    #expect(try await repo.lines("branch", "--list", "lonely").count == 1)
    #expect(try await deleteBranch(repo.git, name: "lonely", force: true) == .deleted)
    #expect(try await repo.lines("branch", "--list", "lonely").isEmpty)
  }

  @Test func aRemoteBranchIsDeletedOnTheRemote() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("branch", "gone-soon")
    let origin = try await repo.addOrigin()
    #expect(try await repo.lines("ls-remote", "--heads", origin).contains { $0.hasSuffix("refs/heads/gone-soon") })
    try await deleteRemoteBranch(repo.git, remote: "origin", name: "origin/gone-soon")
    #expect(try await repo.lines("ls-remote", "--heads", origin).allSatisfy { !$0.hasSuffix("refs/heads/gone-soon") })
  }
}

struct TagTests {
  @Test func aLightweightTagIsACommitPointerAndAnAnnotatedOneIsAnObject() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await createTag(repo.git, name: "light", at: "HEAD")
    try await createTag(repo.git, name: "heavy", at: "HEAD", message: "release notes")
    #expect(try await repo.git.run(["cat-file", "-t", "light"]).trimmingCharacters(in: .whitespacesAndNewlines) == "commit")
    #expect(try await repo.git.run(["cat-file", "-t", "heavy"]).trimmingCharacters(in: .whitespacesAndNewlines) == "tag")
    try await deleteTag(repo.git, name: "light")
    #expect(try await repo.lines("tag", "--list") == ["heavy"])
  }

  @Test func aTagIsPushedToARemote() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    let origin = try await repo.addOrigin()
    try await createTag(repo.git, name: "v9", at: "HEAD")
    try await pushTag(repo.git, remote: "origin", name: "v9")
    #expect(try await repo.lines("ls-remote", "--tags", origin).contains { $0.hasSuffix("refs/tags/v9") })
  }
}

struct StashTests {
  @Test func aStashTakesUntrackedFilesAndCanBeAppliedPoppedAndDropped() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("a.txt", "two\n")
    try repo.write("loose.txt", "untracked\n")
    try await createStash(repo.git, message: "  parked  ")
    let afterStash = try await readStatus(repo.git)
    #expect(afterStash.changed.isEmpty && afterStash.untracked.isEmpty)
    #expect(try await repo.lines("stash", "list").first?.contains("parked") == true)

    try await applyStash(repo.git, ref: "stash@{0}")
    #expect(try await repo.lines("stash", "list").count == 1)
    try await repo.sh("checkout", "-q", "--", "a.txt")
    try FileManager.default.removeItem(atPath: repo.path + "/loose.txt")
    try await popStash(repo.git, ref: "stash@{0}")
    #expect(try await repo.lines("stash", "list").isEmpty)
    try await createStash(repo.git)
    try await dropStash(repo.git, ref: "stash@{0}")
    #expect(try await repo.lines("stash", "list").isEmpty)
  }

  @Test func nothingToStashIsSaidAndAConflictingApplyStopsWithAMessage() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    #expect(await refused { try await createStash(repo.git) } == "There are no changes to stash.")

    try repo.write("a.txt", "stashed\n")
    try await createStash(repo.git)
    try await repo.commit("moved on", file: "a.txt", text: "different\n")
    let message = await refused { try await applyStash(repo.git, ref: "stash@{0}") }
    #expect(message == "Applying the stash stopped on conflicts. Resolve them in the Changes tab, then continue or abort.")
  }
}
