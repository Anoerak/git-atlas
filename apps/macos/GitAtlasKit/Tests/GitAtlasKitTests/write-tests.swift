import Foundation
import Testing
@testable import GitAtlasKit

private func subjects(_ repo: FixtureRepo) async throws -> [String] {
  (try? await repo.git.run(["log", "--format=%s"]))?.components(separatedBy: "\n").filter { !$0.isEmpty } ?? []
}

struct WriteTests {
  @Test func stagingAndUnstagingMoveAFileBetweenTheGroups() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("a.txt", "two\n")
    try repo.write("new file.txt", "x\n")
    try await stage(repo.git, paths: ["a.txt", "new file.txt"])
    var status = try await readStatus(repo.git)
    #expect(status.staged.map(\.path) == ["a.txt", "new file.txt"])
    #expect(status.changed.isEmpty && status.untracked.isEmpty)
    try await unstage(repo.git, paths: ["new file.txt"])
    status = try await readStatus(repo.git)
    #expect(status.staged.map(\.path) == ["a.txt"] && status.untracked.map(\.path) == ["new file.txt"])
    try await unstageAll(repo.git)
    status = try await readStatus(repo.git)
    #expect(status.staged.isEmpty && status.changed.map(\.path) == ["a.txt"])
  }

  @Test func theFirstCommitOfAnUnbornBranchCanBeStagedUnstagedAndMade() async throws {
    let repo = try await FixtureRepo()
    try repo.write("a.txt", "one\n")
    try await stage(repo.git, paths: ["a.txt"])
    try await unstage(repo.git, paths: ["a.txt"])
    #expect(try await readStatus(repo.git).untracked.map(\.path) == ["a.txt"])
    try await stage(repo.git, paths: ["a.txt"])
    try await commit(repo.git, message: "First", amend: false)
    #expect(try await subjects(repo) == ["First"])
  }

  @Test func aCommitKeepsItsMultiLineMessageAndStartsClean() async throws {
    let repo = try await FixtureRepo()
    try repo.write("a.txt", "one\n")
    try await stage(repo.git, paths: ["a.txt"])
    try await commit(repo.git, message: "  Subject line\n\nBody with a % and a \"quote\".\n\n", amend: false)
    let view = try await readCommit(repo.git, hash: "HEAD")
    #expect(view.detail.subject == "Subject line")
    #expect(view.detail.body == "Body with a % and a \"quote\".")
    let status = try await readStatus(repo.git)
    #expect(status.staged.isEmpty && status.changed.isEmpty && status.untracked.isEmpty)
  }

  @Test func aCommitWithoutAMessageOrWithNothingStagedIsRefusedAndChangesNothing() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try repo.write("a.txt", "two\n")
    try await stage(repo.git, paths: ["a.txt"])
    await #expect(throws: ActionRefused.self) { try await commit(repo.git, message: "  \n", amend: false) }
    try await unstageAll(repo.git)
    await #expect(throws: ActionRefused.self) { try await commit(repo.git, message: "Whatever", amend: false) }
    #expect(try await subjects(repo) == ["base"])
  }

  @Test func amendWithAnEmptyMessageKeepsTheOldOneAndWithANewMessageReplacesIt() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    try await repo.commit("Second", file: "b.txt", text: "b\n")
    try repo.write("b.txt", "bb\n")
    try await stage(repo.git, paths: ["b.txt"])
    try await commit(repo.git, message: "", amend: true)
    #expect(try await subjects(repo) == ["Second", "base"])
    #expect(try await readCommit(repo.git, hash: "HEAD").files.map(\.path) == ["b.txt"])
    try await commit(repo.git, message: "Renamed second", amend: true)
    #expect(try await subjects(repo) == ["Renamed second", "base"])
  }

  @Test func aHookThatRefusesTheCommitReportsItsOwnWordsAndLeavesTheIndexAlone() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "one\n")
    let hook = repo.path + "/.git/hooks/pre-commit"
    try "#!/bin/sh\necho '== CHECKS =='\necho 'a.txt: 1 problem'\necho 'Commit blocked: fix it' >&2\nexit 1\n".write(toFile: hook, atomically: true, encoding: .utf8)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: hook)
    try repo.write("a.txt", "two\n")
    try await stage(repo.git, paths: ["a.txt"])
    do {
      try await commit(repo.git, message: "Nope", amend: false)
      Issue.record("the hook should have stopped the commit")
    } catch let error as GitError {
      // Git sends a hook's output to stderr. Like the extension, a short report is summed up by its first line and the whole of it is in `output`.
      #expect(error.message == "== CHECKS ==")
      #expect(error.output.components(separatedBy: "\n") == ["== CHECKS ==", "a.txt: 1 problem", "Commit blocked: fix it"])
    }
    #expect(try await readStatus(repo.git).staged.map(\.path) == ["a.txt"])
    #expect(try await subjects(repo) == ["base"])
  }
}
