import Foundation
import Testing
@testable import GitAtlasKit

struct CommitDetailTests {
  @Test func nameStatusReadsRenamesAndCopiesWithBothPaths() {
    let files = parseNameStatus(["M", "a.ts", "R100", "old.ts", "new.ts", "D", "gone.ts", "A", "added.ts", ""].joined(separator: "\0"))
    #expect(files.map(\.status) == [.M, .R, .D, .A])
    #expect(files.map(\.path) == ["a.ts", "new.ts", "gone.ts", "added.ts"])
    #expect(files.map(\.oldPath) == [nil, "old.ts", nil, nil])
  }

  @Test func theDetailKeepsABodyThatHoldsTheFieldSeparator() throws {
    let f = fieldSeparator
    let text = ["h1", "p1 p2", "Ada", "a@b", "5", "Subject", "Grace", "7", "line one\(f)still the body\n\n"].joined(separator: f) + "\0"
    let detail = try #require(parseDetail(text))
    #expect(detail.parents == ["p1", "p2"] && detail.committerName == "Grace" && detail.committerTime == 7)
    #expect(detail.body == "line one\(f)still the body")
  }

  @Test func aCommitShowsItsFilesAgainstTheFirstParentAndARootCommitAgainstTheEmptyTree() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("root", file: "a.txt", text: "one\ntwo\n")
    try await repo.commit("second", file: "a.txt", text: "one\nthree\nfour\n")
    let second = try await readCommit(repo.git, hash: "HEAD")
    #expect(second.files == [FileChange(path: "a.txt", oldPath: nil, status: .M, additions: 2, deletions: 1)])
    #expect(second.authorAvatar == "b5fc85e55755f9e0d030a10ab4429b6b2944855f9a0d60077fe832becbc41d72")
    let root = try await readCommit(repo.git, hash: "HEAD~1")
    #expect(root.detail.parents.isEmpty)
    #expect(root.files == [FileChange(path: "a.txt", oldPath: nil, status: .A, additions: 2, deletions: 0)])
  }

  @Test func anUnknownCommitThrows() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("root")
    await #expect(throws: GitError.self) { try await readCommit(repo.git, hash: String(repeating: "0", count: 40)) }
  }
}

// The details equal what the extension shows for the same commits.
@Suite(.callsNode, .enabled(if: ExtensionDump.available, "needs node and the git-atlas extension next to this project"))
struct CommitParityTests {
  @Test func everyCommitOfTheBusyRepositoryIncludingMergesAndRenames() async throws {
    let repo = try await Scenario.busy()
    let hashes = try await repo.git.run(["rev-list", "--all"]).components(separatedBy: "\n").filter { !$0.isEmpty }
    let theirs = try ExtensionDump.run(repo, filter: GraphFilter(), limit: 100, commits: hashes)
    #expect(theirs.commits.count == hashes.count)
    for hash in hashes { #expect(try await readCommit(repo.git, hash: hash) == theirs.commits[hash], "commit \(hash.prefix(7))") }
  }
}
