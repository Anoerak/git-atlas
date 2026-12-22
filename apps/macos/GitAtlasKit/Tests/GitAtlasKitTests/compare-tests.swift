import Foundation
import Testing
@testable import GitAtlasKit

// main: base, then "main only" (m.txt); topic split from base: "topic one" (t.txt), "topic two" (t.txt again). a.txt is shared.
private func split() async throws -> FixtureRepo {
  let r = try await FixtureRepo()
  try await r.commit("base", file: "a.txt", text: "a\n")
  try await r.sh("checkout", "-q", "-b", "topic")
  try await r.commit("topic one", file: "t.txt", text: "t1\n")
  try await r.commit("topic two", file: "t.txt", text: "t1\nt2\n")
  try await r.sh("checkout", "-q", "main")
  try await r.commit("main only", file: "m.txt", text: "m\n")
  return r
}

@Suite("Compare")
struct CompareTests {
  @Test func eachSideListsItsOwnCommitsAndTheMergeBase() async throws {
    let r = try await split()
    let data = try await readCompare(r.git, base: "main", target: "topic", mode: .tips)
    #expect(data.onlyInTarget.map(\.subject) == ["topic two", "topic one"])
    #expect(data.onlyInBase.map(\.subject) == ["main only"])
    #expect(data.targetCount == 2 && data.baseCount == 1)
    #expect(data.mergeBase == (try await r.rev("main~1")))
  }

  @Test func theModesChooseWhichFilesDiffer() async throws {
    let r = try await split()
    let paths = { (data: CompareData) in data.files.map(\.path).sorted() }
    #expect(paths(try await readCompare(r.git, base: "main", target: "topic", mode: .tips)) == ["m.txt", "t.txt"])
    let since = try await readCompare(r.git, base: "main", target: "topic", mode: .mergeBase)
    #expect(paths(since) == ["t.txt"])
    #expect(since.additions == 2 && since.deletions == 0)
    try r.write("loose.txt", "x\n")
    try await r.sh("add", "loose.txt")
    #expect(paths(try await readCompare(r.git, base: "main", target: "topic", mode: .workingTree)) == ["loose.txt"])
  }

  @Test func aDiffOfACompareFileUsesTheSameSides() async throws {
    let r = try await split()
    let file = FileChange(path: "t.txt", oldPath: nil, status: .A, additions: 2, deletions: 0)
    let diff = try await readDiff(r.git, .compare(base: "main", target: "topic", mode: .mergeBase, file: file))
    #expect(diff.hunks.first?.lines.filter { $0.kind == .added }.map(\.text) == ["t1", "t2"])
    #expect(DiffTarget.compare(base: "a", target: "b", mode: .tips, file: file).isWorkingTree == false)
  }

  @Test func aCleanMergeCountsWhatComesIn() async throws {
    let r = try await split()
    let preview = try await readMergePreview(r.git, base: "main", target: "topic")
    #expect(preview.supported && preview.error == nil && preview.conflicts.isEmpty)
    #expect(preview.incomingCount == 2 && preview.files == 1 && preview.additions == 2)
    #expect(preview.incoming.count == 2 && !preview.fastForward)
    let banner = try #require(mergeBanner(preview))
    #expect(!banner.warns && banner.title == "Merges cleanly")
    #expect(banner.text.contains("2 commits, 1 file"))
  }

  @Test func aConflictNamesTheFiles() async throws {
    let r = try await FixtureRepo()
    try await r.commit("base", file: "c.txt", text: "base\n")
    try await r.sh("checkout", "-q", "-b", "other")
    try await r.commit("other change", file: "c.txt", text: "other\n")
    try await r.sh("checkout", "-q", "main")
    try await r.commit("main change", file: "c.txt", text: "main\n")
    let preview = try await readMergePreview(r.git, base: "main", target: "other")
    #expect(preview.conflicts == ["c.txt"])
    let banner = try #require(mergeBanner(preview))
    #expect(banner.warns && banner.title == "Would conflict in 1 file")
    // Nothing changed: the preview must not leave a merge behind.
    #expect(await readOperation(r.git) == nil)
    #expect(try await r.lines("status", "--short") == [])
  }

  @Test func aFastForwardAndAnUpToDateBranchAreRecognised() async throws {
    let r = try await split()
    try await r.sh("checkout", "-q", "-b", "ahead", "topic")
    try await r.commit("ahead one", file: "z.txt", text: "z\n")
    let ff = try await readMergePreview(r.git, base: "topic", target: "ahead")
    #expect(ff.fastForward && ff.incomingCount == 1 && ff.conflicts.isEmpty)
    let none = try await readMergePreview(r.git, base: "ahead", target: "topic")
    #expect(none.incomingCount == 0)
    #expect(mergeBanner(none) == nil)
  }

  @Test func uncommittedFilesInTheWayAreReported() async throws {
    let r = try await split()
    try r.write("t.txt", "mine\n")
    try r.write("other.txt", "x\n")
    try await r.sh("add", "other.txt")
    let preview = try await readMergePreview(r.git, base: "main", target: "topic")
    #expect(preview.uncommitted == 2 && preview.staged == ["other.txt"])
    // The untracked t.txt is in the way of the t.txt that topic adds.
    #expect(preview.overlap == ["t.txt"])
    try await r.sh("checkout", "-q", "main")
    try await r.sh("checkout", "-q", "-b", "wide", "main")
    try await r.commit("main t", file: "t.txt", text: "main version\n")
    try await r.sh("checkout", "-q", "-b", "wider", "main~1")
    try await r.commit("wider t", file: "t.txt", text: "wider version\n")
    try await r.sh("checkout", "-q", "main")
    try r.write("t.txt", "dirty\n")
    let overlapping = try await readMergePreview(r.git, base: "main", target: "wider")
    #expect(overlapping.overlap == ["t.txt"])
  }

  @Test func unrelatedHistoriesGiveAnErrorNotAThrow() async throws {
    let r = try await split()
    try await r.sh("checkout", "-q", "--orphan", "unrelated")
    try await r.commit("island", file: "island.txt", text: "i\n")
    let preview = try await readMergePreview(r.git, base: "main", target: "unrelated")
    #expect(preview.error?.isEmpty == false)
    #expect(try #require(mergeBanner(preview)).warns)
  }

  @Test func conflictOutputNeedsATreeId() {
    let tree = String(repeating: "a", count: 40)
    #expect(parseConflicts("\(tree)\0a.txt\0b.txt\0a.txt\0") == ["a.txt", "b.txt"])
    #expect(parseConflicts("fatal: refusing to merge") == nil)
  }
}
