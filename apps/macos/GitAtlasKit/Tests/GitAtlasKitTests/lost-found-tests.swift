import Foundation
import Testing
@testable import GitAtlasKit

private func subjects(_ tips: [LostTip]) -> [String] { tips.map { "\($0.commit.subject) (\($0.commits))" } }

private func commit(_ hash: String, _ parents: [String], _ time: Int) -> LostCommit {
  LostCommit(hash: hash, parents: parents, time: time, author: "a", subject: hash)
}

private func repoWithCommits(_ messages: String...) async throws -> FixtureRepo {
  let repo = try await FixtureRepo()
  for message in messages { try await repo.commit(message) }
  return repo
}

struct LostFoundTests {
  @Test func aHardResetLeavesOneLineWithTheNewestAsItsTip() async throws {
    let repo = try await repoWithCommits("one", "two", "three")
    let before = try await repo.head()
    try await repo.sh("reset", "-q", "--hard", "HEAD~2")
    let found = try await readLost(repo.git)
    #expect(subjects(found) == ["three (2)"])
    #expect(found.first?.commit.hash == before)
    #expect(found.first?.commit.author == "Ada Lovelace")
  }

  @Test func nothingDroppedFindsNothingAndSoDoesARepositoryWithoutACommit() async throws {
    let empty = try await FixtureRepo()
    #expect(try await readLost(empty.git).isEmpty)
    #expect(try await readLostDeep(empty.git).isEmpty)
    let repo = try await repoWithCommits("one", "two")
    #expect(try await readLost(repo.git).isEmpty)
  }

  @Test func aDeletedBranchIsStillFoundByTheDeepSearchWhenTheReflogsForgot() async throws {
    let repo = try await repoWithCommits("one")
    try await repo.sh("checkout", "-q", "-b", "feat")
    try await repo.commit("feat one")
    try await repo.commit("feat two")
    try await repo.sh("checkout", "-q", "main")
    try await repo.sh("branch", "-q", "-D", "feat")
    #expect(subjects(try await readLost(repo.git)) == ["feat two (2)"])
    try await repo.sh("reflog", "expire", "--expire=now", "--all")
    #expect(try await readLost(repo.git).isEmpty)
    #expect(subjects(try await readLostDeep(repo.git)) == ["feat two (2)"])
  }

  @Test func aStashOnTheListIsNotLostAndADroppedOneIs() async throws {
    let repo = try await repoWithCommits("one")
    for name in ["older", "newer"] {
      try repo.write("\(name).txt", "wip\n")
      try await repo.sh("add", "-A")
      try await repo.sh("stash", "push", "-q", "-m", name)
    }
    #expect(try await readLost(repo.git).isEmpty)
    #expect(try await readLostDeep(repo.git).isEmpty)
    try await repo.sh("stash", "drop", "-q", "stash@{1}")
    #expect(try await readLostDeep(repo.git).map(\.commit.subject) == ["On main: older"])
  }

  @Test func aCommitOnlyAnotherWorktreeHoldsIsNotLost() async throws {
    let repo = try await repoWithCommits("one")
    let other = repo.root + "/other"
    try await repo.sh("worktree", "add", "-q", "--detach", other)
    try await repo.sh("commit", "-q", "--allow-empty", "-m", "detached over there", in: other)
    #expect(try await readLost(repo.git).isEmpty)
    #expect(try await readLostDeep(repo.git).isEmpty)
  }

  @Test func keepingACommitGivesItABranchAndMovesNothingElse() async throws {
    let repo = try await repoWithCommits("one", "Fix the parser, again!")
    let lost = try await repo.head()
    try await repo.sh("reset", "-q", "--hard", "HEAD~1")
    let head = try await repo.head()
    let name = try await keepLost(repo.git, hash: lost, subject: "Fix the parser, again!")
    #expect(name == "recovered/fix-the-parser-again")
    #expect(try await repo.rev("refs/heads/\(name)") == lost)
    #expect(try await repo.head() == head)
    #expect(try await readLost(repo.git).isEmpty)
    #expect(try await keepLost(repo.git, hash: lost, subject: "Fix the parser, again!") == "recovered/fix-the-parser-again-2")
  }

  @Test func theDetailIsTheMessageAndTheFilesAndAMergeListsNone() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "a.txt", text: "a\n")
    try repo.write("a.txt", "changed\n")
    try repo.write("with space.txt", "b\n")
    try await repo.sh("add", "-A")
    try await repo.sh("commit", "-q", "-m", "two\n\nA longer explanation.")
    let detail = try await readLostDetail(repo.git, hash: try await repo.head())
    #expect(detail.message == "two\n\nA longer explanation.")
    #expect(detail.files.map { "\($0.status.rawValue) \($0.path)" } == ["M a.txt", "A with space.txt"])
    #expect(!detail.merge && detail.more == 0)
    let root = try await readLostDetail(repo.git, hash: try await repo.rev("HEAD~1"))
    #expect(root.files.map(\.path) == ["a.txt"])
    try await repo.sh("checkout", "-q", "-b", "side", "HEAD~1")
    try await repo.commit("side")
    try await repo.sh("checkout", "-q", "main")
    try await repo.sh("merge", "-q", "--no-ff", "-m", "join", "side")
    let merged = try await readLostDetail(repo.git, hash: try await repo.head())
    #expect(merged.merge && merged.files.isEmpty)
  }

  @Test func aForkGivesTwoTipsThatShareTheirBase() {
    let tips = lostTips([commit("a", ["root"], 10), commit("b", ["a"], 20), commit("c", ["b"], 30), commit("d", ["b"], 40)])
    #expect(tips.map { "\($0.commit.hash) \($0.commits)" } == ["d 3", "c 3"])
  }

  @Test func theBranchNameIsMadeOfTheWordsOfTheSubject() {
    let hash = "0123456789abcdef"
    let none = { (_: String) in false }
    #expect(recoveredName(subject: "  [WIP] fix: a/b  ", hash: hash, taken: none) == "recovered/wip-fix-a-b")
    #expect(recoveredName(subject: "", hash: hash, taken: none) == "recovered/0123456")
    #expect(recoveredName(subject: "\u{4fee}\u{6b63}", hash: hash, taken: none) == "recovered/0123456")
    let long = recoveredName(subject: String(repeating: "word ", count: 30), hash: hash, taken: none)
    #expect(long.count <= "recovered/".count + 40 && !long.hasSuffix("-"))
    #expect(recoveredName(subject: "x", hash: hash) { ["recovered/x", "recovered/x-2"].contains($0) } == "recovered/x-3")
  }

  @Test func aLineThatIsNotACommitIsSkipped() {
    let text = "0123456789abcdef\u{1f}fedcba9876543210 0011223\u{1f}1700000000\u{1f}Ann\u{1f}A subject\nnot a hash\u{1f}\u{1f}1\u{1f}x\u{1f}y\n\n"
    let found = parseLost(text)
    #expect(found.count == 1)
    #expect(found.first?.parents.count == 2 && found.first?.subject == "A subject")
  }
}
