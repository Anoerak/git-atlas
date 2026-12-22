import Foundation
import Testing
@testable import GitAtlasKit

struct WhereReadTests {
  // main: base -> (feature: one) merged as a pull request -> tagged v1; `late` was cut from base and never got it.
  private func merged() async throws -> (repo: FixtureRepo, one: String, base: String) {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    let base = try await repo.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    try await repo.sh("branch", "late")
    try await repo.sh("switch", "-q", "-c", "feature")
    try await repo.commit("one", file: "b.txt", text: "b\n")
    let one = try await repo.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    try await repo.sh("switch", "-q", "main")
    try await repo.sh("merge", "--no-ff", "-q", "-m", "Merge pull request #7 from ada/x", "feature")
    try await repo.sh("tag", "-a", "v1", "-m", "v1")
    return (repo, one, base)
  }

  @Test func aCommitOnABranchThatWasMergedByPullRequestIsTraced() async throws {
    let (repo, one, _) = try await merged()
    let data = try await readWhere(repo.git, hash: one)
    #expect(data.steps.map(\.strong) == ["Written", "Merged into main", "First released in v1"])
    #expect(data.steps[0].chip == "feature")
    #expect(data.steps[1].rest == " by pull request #7")
    #expect(data.stats.pullRequest == 7)
    #expect(data.have == ["feature", "main"])
    #expect(data.missing == ["late"])
    #expect(data.text.hasPrefix("Where did \(shortHash(one)) go?\none (Ada L., "))
  }

  @Test func aCommitMadeOnTheMainBranchIsCommittedThereNotMerged() async throws {
    let (repo, _, base) = try await merged()
    let data = try await readWhere(repo.git, hash: base)
    #expect(data.steps.map(\.strong) == ["Committed", "First released in v1"])
    #expect(data.steps[0].chip == "main")
    #expect(data.stats.pullRequest == nil)
    #expect(data.missing == [])
  }

  @Test func aCommitNotInTheMainBranchYetSaysNoReleaseHasIt() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    try await repo.sh("tag", "v1")
    try await repo.sh("switch", "-q", "-c", "wip")
    try await repo.commit("two", file: "c.txt", text: "c\n")
    let two = try await repo.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    let data = try await readWhere(repo.git, hash: two)
    #expect(data.steps.map(\.strong) == ["Written", "Not in a release yet"])
    #expect(data.steps[1].pending)
    #expect(data.steps[1].detail.contains("is not in main yet"))
    #expect(data.have == ["wip"])
    #expect(data.missing == ["main"])
  }

  @Test func aRemotesHeadIsNotListedAsABranchThatLacksTheCommit() async throws {
    let source = try await FixtureRepo()
    try await source.commit("base", file: "a.txt", text: "a\n")
    let clone = try await FixtureRepo(initialise: false)
    try await clone.sh("clone", "-q", source.path, ".")
    try await clone.sh("switch", "-q", "-c", "wip")
    try await clone.commit("two", file: "c.txt", text: "c\n")
    let two = try await clone.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    let data = try await readWhere(clone.git, hash: two)
    #expect(data.missing == ["main", "origin/main"])
    #expect(!data.text.contains("origin,") && !data.text.hasSuffix("origin"))
  }

  @Test func anUnknownCommitFailsWithAMessage() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    await #expect(throws: GitError.self) { try await readWhere(repo.git, hash: "0000000000000000000000000000000000000000") }
  }
}
