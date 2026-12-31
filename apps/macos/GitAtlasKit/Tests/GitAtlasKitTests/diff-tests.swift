import Foundation
import Testing
@testable import GitAtlasKit

struct ParseDiffTests {
  private let sample = """
  diff --git a/src/a.ts b/src/a.ts
  index 1111111..2222222 100644
  --- a/src/a.ts
  +++ b/src/a.ts
  @@ -1,4 +1,5 @@ function first()
   one
  -two
  +TWO
  +two and a half
   three
  @@ -20,2 +21,2 @@
   twenty
  -old
  \\ No newline at end of file
  +new

  """

  @Test func hunksKeepTheirNumbersKindsAndSection() {
    let diff = parseDiff(sample, path: "src/a.ts")
    #expect(diff.hunks.count == 2)
    #expect(diff.hunks[0].header == "@@ -1,4 +1,5 @@" && diff.hunks[0].section == "function first()")
    #expect(diff.hunks[1].header == "@@ -20,2 +21,2 @@" && diff.hunks[1].section.isEmpty)
    #expect(diff.hunks[0].lines.map(\.kind) == [.context, .removed, .added, .added, .context])
    #expect(diff.hunks[0].lines.map(\.oldNumber) == [1, 2, nil, nil, 3])
    #expect(diff.hunks[0].lines.map(\.newNumber) == [1, nil, 2, 3, 4])
    #expect(diff.hunks[1].lines.map(\.text) == ["twenty", "old", "No newline at end of file", "new"])
    #expect(diff.hunks[1].lines[1].oldNumber == 21 && diff.hunks[1].lines[3].newNumber == 22)
    #expect(diff.additions == 3 && diff.deletions == 2 && !diff.truncated && diff.note == nil)
  }

  @Test func aBlankContextLineWithItsSpaceStrippedStaysInTheHunk() {
    let diff = parseDiff("@@ -1,3 +1,3 @@\n a\n\n-b\n+c\n", path: "x")
    #expect(diff.hunks[0].lines.map(\.kind) == [.context, .context, .removed, .added])
    #expect(diff.hunks[0].lines[1].oldNumber == 2 && diff.hunks[0].lines[2].oldNumber == 3)
  }

  @Test func nothingToShowSaysWhy() {
    #expect(parseDiff("diff --git a/i.png b/i.png\nBinary files a/i.png and b/i.png differ\n", path: "i.png").note == "Binary file, not shown")
    #expect(parseDiff("diff --git a/a b/b\nsimilarity index 100%\nrename from a\nrename to b\n", path: "b", oldPath: "a").note == "Renamed, the content is the same")
    #expect(parseDiff("diff --git a/a b/a\nold mode 100644\nnew mode 100755\n", path: "a").note == "Only the file mode changed")
    #expect(parseDiff("", path: "a").note == "No differences")
  }

  @Test func aLongFileIsCutAtTheLimitAndSaysSo() {
    let body = (1...50).map { "+line \($0)" }.joined(separator: "\n")
    let diff = parseDiff("@@ -0,0 +1,50 @@\n" + body + "\n", path: "big", limit: 20)
    #expect(diff.truncated)
    #expect(diff.hunks[0].lines.count == 20)
  }
}

struct ReadDiffTests {
  @Test func eachSideIsTheOneTheExtensionCompares() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\ntwo\nthree\n")
    try repo.write("a.txt", "one\n2\nthree\n")
    try await stage(repo.git, paths: ["a.txt"])
    try repo.write("a.txt", "one\n2\nthree\nfour\n")
    let file = FileChange(path: "a.txt", oldPath: nil, status: .M, additions: nil, deletions: nil)

    let staged = try await readDiff(repo.git, .staged(file))
    #expect(staged.hunks.flatMap(\.lines).filter { $0.kind != .context }.map(\.text) == ["two", "2"])
    let unstaged = try await readDiff(repo.git, .unstaged(file))
    #expect(unstaged.hunks.flatMap(\.lines).filter { $0.kind != .context }.map(\.text) == ["four"])
  }

  @Test func aCommitIsComparedWithItsFirstParentAndARootWithNothing() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("root", file: "a.txt", text: "one\n")
    let root = try await repo.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    try await repo.commit("second", file: "a.txt", text: "one\ntwo\n")
    let second = try await repo.sh("rev-parse", "HEAD").trimmingCharacters(in: .whitespacesAndNewlines)
    let file = FileChange(path: "a.txt", oldPath: nil, status: .M, additions: nil, deletions: nil)

    let diff = try await readDiff(repo.git, .commit(hash: second, parent: root, file: file))
    #expect(diff.additions == 1 && diff.deletions == 0)
    let first = try await readDiff(repo.git, .commit(hash: root, parent: nil, file: FileChange(path: "a.txt", oldPath: nil, status: .A, additions: nil, deletions: nil)))
    #expect(first.additions == 1 && first.hunks.count == 1)
  }

  @Test func aRenameIsFollowedWhenBothPathsAreGiven() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "old.txt", text: "a\nb\nc\nd\n")
    try await repo.sh("mv", "old.txt", "new.txt")
    try repo.write("new.txt", "a\nb\nc\nD\n")
    try await stage(repo.git, paths: ["new.txt"])
    let file = FileChange(path: "new.txt", oldPath: "old.txt", status: .R, additions: nil, deletions: nil)
    let diff = try await readDiff(repo.git, .staged(file))
    #expect(diff.additions == 1 && diff.deletions == 1 && diff.oldPath == "old.txt")
  }

  @Test func anUntrackedFileIsAllAddedAndABinaryOneIsNotShown() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "x\n")
    try repo.write("n.txt", "one\ntwo\n")
    try Data([0x89, 0x50, 0x00, 0x01]).write(to: URL(fileURLWithPath: repo.path).appendingPathComponent("p.bin"))
    let text = try await readDiff(repo.git, .untracked(FileChange(path: "n.txt", oldPath: nil, status: .U, additions: nil, deletions: nil)))
    #expect(text.additions == 2 && text.hunks[0].lines.map(\.newNumber) == [1, 2])
    let binary = try await readDiff(repo.git, .untracked(FileChange(path: "p.bin", oldPath: nil, status: .U, additions: nil, deletions: nil)))
    #expect(binary.binary && binary.hunks.isEmpty)
    let gone = try await readDiff(repo.git, .untracked(FileChange(path: "missing.txt", oldPath: nil, status: .U, additions: nil, deletions: nil)))
    #expect(gone.note == "The file is not in the working tree")
  }

  @Test func aConflictedFileShowsItsMarkers() async throws {
    let repo = try await Scenario.conflict(.merge)
    let status = try await readStatus(repo.git)
    let file = try #require(status.conflicted.first)
    let diff = try await readDiff(repo.git, .conflicted(file))
    let lines = diff.hunks.flatMap(\.lines)
    let marked: [String] = lines.filter { $0.kind == .conflict }.map { String($0.text.prefix(7)) }
    #expect(marked == ["<<<<<<<", "=======", ">>>>>>>"])
    #expect(lines.contains { $0.kind == .context })
  }
}

struct SplitDiffTests {
  @Test func removedAndAddedLinesPairUpAndTheShorterSideIsEmpty() {
    let diff = parseDiff("@@ -1,4 +1,5 @@\n a\n-b\n-c\n+B\n+C\n+D\n e\n", path: "x")
    let rows = splitRows(diff.hunks[0])
    #expect(rows.map { $0.left?.text } == ["a", "b", "c", nil, "e"])
    #expect(rows.map { $0.right?.text } == ["a", "B", "C", "D", "e"])
    #expect(rows[1].left?.oldNumber == 2 && rows[3].right?.newNumber == 4)
  }

  @Test func anAddedFileHasOnlyARightColumn() {
    let diff = parseDiff("@@ -0,0 +1,2 @@\n+one\n+two\n", path: "x")
    let rows = splitRows(diff.hunks[0])
    #expect(rows.count == 2 && rows.allSatisfy { $0.left == nil })
  }

  @Test func theNoNewlineNoteStaysOnTheSideOfItsLine() {
    let oldSide = splitRows(parseDiff("@@ -1 +1 @@\n-old\n\\ No newline at end of file\n+new\n", path: "x").hunks[0])
    #expect(oldSide.count == 2 && oldSide[1].left?.kind == .note && oldSide[1].right == nil)
    let newSide = splitRows(parseDiff("@@ -1 +1 @@\n-old\n+new\n\\ No newline at end of file\n", path: "x").hunks[0])
    #expect(newSide.count == 2 && newSide[1].right?.kind == .note && newSide[1].left == nil)
  }
}

struct AvatarURLTests {
  @Test func aHashBecomesAGravatarAddressAndAnEmptyOneDoesNot() {
    #expect(gravatarURL(hash: "abc", size: 36)?.absoluteString == "https://gravatar.com/avatar/abc?s=36&d=404")
    #expect(gravatarURL(hash: "", size: 36) == nil)
    #expect(authorPictureURL(key: "abc", size: 36) == gravatarURL(hash: "abc", size: 36))
    #expect(authorPictureURL(key: "github:49699333", size: 54)?.absoluteString == "https://avatars.githubusercontent.com/u/49699333?s=54")
    #expect(authorPictureURL(key: "", size: 36) == nil)
    #expect(gravatarURL(hash: "abc", size: 36, base: "http://127.0.0.1:8931/avatar/")?.host == "127.0.0.1")
  }

  @Test func onlyHttpsAndTheLoopbackStandInAreFollowed() {
    #expect(avatarURL("https://avatars.example.com/u/1?v=4", size: 48)?.absoluteString.contains("s=48") == true)
    #expect(avatarURL("http://127.0.0.1:8931/avatar/ada", size: 48) != nil)
    #expect(avatarURL("http://example.com/a.png", size: 48) == nil)
    #expect(avatarURL("file:///etc/passwd", size: 48) == nil)
    #expect(avatarURL(nil, size: 48) == nil)
  }
}
