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

  // Restoring deletes a folder at the name, with files git has no copy of.
  @Test func aFolderAtADeletedFilesNameStopsEverything() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try await repo.commit("second", file: "name", text: "original\n")
    try repo.write("a.txt", "edited\n")
    try remove(repo, "name")
    try repo.write("name/new-work.txt", "only copy\n")
    let message = await refused { try await discard(repo.git, targets: [DiscardTarget(path: "a.txt"), DiscardTarget(path: "name")]) }
    #expect(message == "Nothing was discarded: restoring name would delete the folder now at name. Move it first.")
    #expect(text(repo, "name/new-work.txt") == "only copy\n" && text(repo, "a.txt") == "edited\n")
  }

  @Test func aFileOrALinkWhereAFolderWasStopsEverything() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "dir/f.txt", text: "one\n")
    try remove(repo, "dir")
    try repo.write("dir", "only copy\n")
    let expected = "Nothing was discarded: restoring dir/f.txt would delete the file now at dir. Move it first."
    #expect(await refused { try await discard(repo.git, targets: [DiscardTarget(path: "dir/f.txt")]) } == expected)
    #expect(text(repo, "dir") == "only copy\n")
    try remove(repo, "dir")
    try FileManager.default.createSymbolicLink(atPath: repo.path + "/dir", withDestinationPath: repo.root)
    #expect(await refused { try await discard(repo.git, targets: [DiscardTarget(path: "dir/f.txt")]) } == expected)
    #expect((try? FileManager.default.destinationOfSymbolicLink(atPath: repo.path + "/dir")) == repo.root)
  }

  @Test func aFolderAtTheOldNameOfARenameStopsEverything() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\ntwo\nthree\n")
    try FileManager.default.moveItem(atPath: repo.path + "/a.txt", toPath: repo.path + "/b.txt")
    try await repo.sh("add", "-N", "b.txt")
    try repo.write("a.txt/new-work.txt", "only copy\n")
    let renamed = targets(try await readStatus(repo.git)).filter { !$0.untracked }
    #expect(renamed.map(\.oldPath) == ["a.txt"])
    #expect(await refused { try await discard(repo.git, targets: renamed) }?.contains("the folder now at a.txt") == true)
    #expect(text(repo, "a.txt/new-work.txt") == "only copy\n" && text(repo, "b.txt") != nil)
  }

  // "git clean" given a folder's name empties it, so a file that has become a folder since it was listed is left alone.
  @Test func anUntrackedFileThatBecameAFolderIsNotCleaned() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("u/new-work.txt", "only copy\n")
    let message = await refused { try await discard(repo.git, targets: [DiscardTarget(path: "u", untracked: true)]) }
    #expect(message == "Nothing was discarded: u is a folder now. Look at it again before discarding.")
    #expect(text(repo, "u/new-work.txt") == "only copy\n")
  }

  // "git rm" follows a link that took a folder's place, also out of the repository.
  @Test func anAddedFileBehindALinkIsNotRemoved() async throws {
    let outside = try await FixtureRepo()
    try outside.write("n", "precious\n")
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("dir/n", "new\n")
    try await repo.sh("add", "-N", "dir/n")
    let added = targets(try await readStatus(repo.git))
    #expect(added.map(\.added) == [true])
    try remove(repo, "dir")
    try FileManager.default.createSymbolicLink(atPath: repo.path + "/dir", withDestinationPath: outside.path)
    let message = await refused { try await discard(repo.git, targets: added) }
    #expect(message == "Nothing was discarded: dir is a file now. Look at it again before discarding.")
    #expect(FileManager.default.fileExists(atPath: outside.path + "/n"))
  }

  // A submodule is a folder by nature, and restoring it deletes nothing.
  @Test func aChangedSubmoduleDoesNotStopTheRest() async throws {
    let other = try await FixtureRepo()
    try await other.commit("inside", file: "i.txt", text: "one\n")
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try await repo.sh("-c", "protocol.file.allow=always", "submodule", "add", "-q", other.path, "sub")
    try await repo.sh("commit", "-q", "-m", "submodule")
    try repo.write("sub/i.txt", "changed inside\n")
    try repo.write("a.txt", "edited\n")
    let changed = targets(try await readStatus(repo.git))
    #expect(changed.map(\.path).sorted() == ["a.txt", "sub"])
    try await discard(repo.git, targets: changed)
    #expect(text(repo, "a.txt") == "one\n" && text(repo, "sub/i.txt") == "changed inside\n")
  }

  @Test func theQuestionNamesTheFilesAndSaysWhatCannotBeUndone() {
    let one = Confirm.discard([DiscardTarget(path: "src/a.rs")])
    #expect(one == Confirmation(question: "Discard changes to src/a.rs?", action: "Discard", detail: "This cannot be undone.", destructive: true))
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
