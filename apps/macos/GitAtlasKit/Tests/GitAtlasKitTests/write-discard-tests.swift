import Foundation
import Testing
@testable import GitAtlasKit

private func text(_ repo: FixtureRepo, _ file: String) -> String? {
  try? String(contentsOfFile: (repo.path as NSString).appendingPathComponent(file), encoding: .utf8)
}

private func remove(_ repo: FixtureRepo, _ file: String) throws {
  try FileManager.default.removeItem(atPath: (repo.path as NSString).appendingPathComponent(file))
}

private func targets(_ status: StatusData) -> [DiscardTarget] {
  status.changed.map { DiscardTarget($0, untracked: false) } + status.untracked.map { DiscardTarget($0, untracked: true) }
}

struct DiscardTests {
  @Test func trackedFilesComeBackAndUntrackedOnesAreDeleted() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try await repo.commit("second", file: "gone.txt", text: "kept\n")
    try repo.write("a.txt", "changed\n")
    try remove(repo, "gone.txt")
    try repo.write("new/deep/n.txt", "new\n")
    try repo.write("keep.txt", "not asked for\n")
    try await discard(repo.git, targets: [DiscardTarget(path: "a.txt"), DiscardTarget(path: "gone.txt"), DiscardTarget(path: "new/deep/n.txt", untracked: true)])
    #expect(text(repo, "a.txt") == "one\n")
    #expect(text(repo, "gone.txt") == "kept\n")
    #expect(text(repo, "new/deep/n.txt") == nil)
    #expect(text(repo, "keep.txt") != nil)
  }

  @Test func whatIsStagedStaysStaged() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("a.txt", "staged\n")
    try await repo.sh("add", "a.txt")
    try repo.write("a.txt", "staged\nand more\n")
    try await discard(repo.git, targets: targets(try await readStatus(repo.git)))
    #expect(text(repo, "a.txt") == "staged\n")
    let status = try await readStatus(repo.git)
    #expect(status.staged.map(\.path) == ["a.txt"] && status.changed.isEmpty)
  }

  // "git checkout" alone would leave such a file empty and still listed.
  @Test func aFileAddedWithIntentToAddIsDeletedAndNotEmptied() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("new.txt", "my work\n")
    try await repo.sh("add", "-N", "new.txt")
    try await discard(repo.git, targets: targets(try await readStatus(repo.git)))
    #expect(text(repo, "new.txt") == nil)
    let status = try await readStatus(repo.git)
    #expect(status.changed.isEmpty && status.untracked.isEmpty)
  }

  @Test func aRenameGoesBackToTheOldName() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\ntwo\nthree\n")
    try FileManager.default.moveItem(atPath: repo.path + "/a.txt", toPath: repo.path + "/b.txt")
    try await repo.sh("add", "-N", "b.txt")
    let status = try await readStatus(repo.git)
    #expect(status.changed.map(\.status) == [.R])
    try await discard(repo.git, targets: targets(status))
    #expect(text(repo, "a.txt") == "one\ntwo\nthree\n")
    #expect(text(repo, "b.txt") == nil)
    #expect(try await readStatus(repo.git).changed.isEmpty)
  }

  @Test func aNameWithGlobCharactersIsOneFile() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.rs", text: "tracked\n")
    try repo.write("a.rs", "edited\n")
    try repo.write("*.rs", "odd\n")
    try repo.write("b.rs", "untracked sibling\n")
    try await discard(repo.git, targets: [DiscardTarget(path: "*.rs", untracked: true)])
    #expect(text(repo, "*.rs") == nil)
    #expect(text(repo, "b.rs") != nil)
    #expect(text(repo, "a.rs") == "edited\n")
  }

  @Test func moreUntrackedFilesThanOneCallTakesAreAllDeleted() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    let names = (0..<250).map { "u/file-\($0).txt" }
    for name in names { try repo.write(name, "x\n") }
    try await discard(repo.git, targets: names.map { DiscardTarget(path: $0, untracked: true) })
    #expect(names.allSatisfy { text(repo, $0) == nil })
  }

  @Test func aPathOutsideTheRepositoryOrInGitsFolderStopsEverything() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("a.txt", "edited\n")
    try "mine\n".write(toFile: repo.root + "/outside.txt", atomically: true, encoding: .utf8)
    for bad in ["../outside.txt", "/etc/hosts", ".git/config", ".GIT/config", "a/../../outside.txt", ""] {
      let message = await refused { try await discard(repo.git, targets: [DiscardTarget(path: "a.txt"), DiscardTarget(path: bad, untracked: true)]) }
      #expect(message?.contains("not touched") == true || message?.contains("no usable name") == true, "\(bad)")
    }
    #expect(text(repo, "a.txt") == "edited\n")
    #expect(FileManager.default.fileExists(atPath: repo.root + "/outside.txt"))
  }

  @Test func theQuestionNamesTheFilesAndSaysWhatCannotBeUndone() {
    let one = Confirm.discard([DiscardTarget(path: "src/a.rs")])
    #expect(one == Confirmation(question: "Discard changes to src/a.rs?", action: "Discard", detail: "This cannot be undone."))
    #expect(Confirm.discard([DiscardTarget(path: "n.txt", untracked: true)]).detail == "Untracked files are deleted. This cannot be undone.")
    #expect(Confirm.discard([DiscardTarget(path: "n.txt", added: true)]).detail == "New files are deleted. This cannot be undone.")
    let many = Confirm.discard((0..<11).map { DiscardTarget(path: "f\($0)", untracked: $0 == 1) })
    let lines = many.detail?.components(separatedBy: "\n") ?? []
    #expect(many.question == "Discard changes to 11 files?")
    #expect(lines.prefix(3) == ["f0", "f1 (untracked)", "f2"])
    #expect(lines.count > 8 && lines[8] == "and 3 more")
    #expect(lines.last == "Untracked files are deleted. This cannot be undone.")
  }
}
