import Foundation
import Testing
@testable import GitAtlasKit

// A history with every kind of move the reflog tells apart.
private func variedHistory() async throws -> FixtureRepo {
  let repo = try await FixtureRepo()
  try await repo.commit("one", file: "a.txt", text: "one\n")
  try await repo.commit("two", file: "b.txt", text: "two\n")
  try await repo.sh("commit", "-q", "--amend", "--allow-empty", "-m", "two amended")
  try await repo.sh("checkout", "-q", "-b", "feat")
  try await repo.commit("feat one")
  try await repo.sh("checkout", "-q", "main")
  try await repo.commit("three")
  try await repo.sh("merge", "-q", "--no-ff", "-m", "Merge feat", "feat")
  try await repo.sh("checkout", "-q", "-b", "topic", "HEAD~2")
  try await repo.commit("topic fix")
  try await repo.sh("checkout", "-q", "main")
  try await repo.sh("cherry-pick", "topic")
  try await repo.sh("revert", "--no-edit", "HEAD")
  try await repo.sh("reset", "-q", "--hard", "HEAD~1")
  try await repo.sh("checkout", "-q", "feat")
  try await repo.sh("rebase", "-q", "main")
  try await repo.sh("checkout", "-q", "--detach", "HEAD~1")
  try await repo.sh("checkout", "-q", "main")
  try await repo.commit("conflict on main", file: "a.txt", text: "main side\n")
  try await repo.sh("checkout", "-q", "-b", "clash", "HEAD~1")
  try await repo.commit("conflict on clash", file: "a.txt", text: "clash side\n")
  await repo.attempt("rebase", "main")
  try await repo.sh("rebase", "--abort")
  return repo
}

@Suite(.callsNode)
struct ReflogParityTests {
  @Test(.enabled(if: ReflogDump.available, "node or the extension is not available")) func everyPointOfAVariedHistoryReadsAndPlansLikeTheExtension() async throws {
    let repo = try await variedHistory()
    let text = try await repo.git.run(["reflog", "show", "--date=unix", "--format=\(reflogFormat)", "--max-count=\(reflogLimit)", "HEAD", "--"])
    let lines = text.components(separatedBy: "\n").filter { !$0.isEmpty }
    #expect(lines.count > 20)

    for current in ["clash", nil] as [String?] {
      let theirs = try ReflogDump.run(text: text, current: current)
      #expect(theirs.count == lines.count)
      for (skip, answer) in theirs.enumerated() {
        let entries = readReflogEntries(lines.dropFirst(skip).joined(separator: "\n"), current: current)
        #expect(entries == answer.entries, "entries differ with the first \(skip) lines dropped, current \(current ?? "detached")")
        let ours = planUndo(entries)
        #expect(ours.plan == answer.plan && ours.reason == answer.reason, "undo differs with the first \(skip) lines dropped, current \(current ?? "detached")")
        #expect(entries.map { reflogEntryText($0.kind, $0.subject) } == answer.text, "text differs at \(skip)")
      }
    }
  }

  @Test func theHistoryHasEveryKindThePlannerHasARuleFor() async throws {
    let repo = try await variedHistory()
    let data = await readReflog(repo.git)
    let kinds = Set(data.entries.map(\.kind))
    for kind: ReflogKind in [.commit, .amend, .merge, .rebase, .reset, .cherryPick, .revert, .checkout] { #expect(kinds.contains(kind), "no \(kind) entry") }
  }
}

@Suite(.callsNode)
struct RemoteURLTests {
  private static let cases = [
    "git@github.com:owner/repo.git", "https://github.com/owner/repo.git", "https://github.com/owner/repo", "https://github.com/owner/repo/",
    "ssh://git@ghe.example.com:2222/team/tool.git", "git@gitlab.com:group/sub/project.git", "https://bitbucket.org/team/repo.git",
    "https://user@host.example.com/a/b.git", "git://github.com/owner/repo.git", "/local/path/to/repo.git", "file:///tmp/repo", "not a url", "",
  ]

  @Test(.enabled(if: ExtensionDump.available, "node or the extension is not available")) func theWebAddressOfACommitMatchesTheExtension() throws {
    for remote in Self.cases {
      let theirs = try extensionCall("core/format/remote-url.ts", "commitUrl", [remote, "abc123"]) as? String
      #expect(commitURL(remoteURL: remote, hash: "abc123") == theirs, "differs for \(remote)")
    }
  }

  @Test func originIsPreferredAndAMissingRemoteIsSaid() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    #expect(await refused { _ = try await remoteCommitPage(repo.git, hash: "abc") } == "This repository has no remote.")
    try await repo.sh("remote", "add", "fork", "git@github.com:me/repo.git")
    try await repo.sh("remote", "add", "origin", "https://github.com/team/repo.git")
    #expect(try await remoteCommitPage(repo.git, hash: "abc").absoluteString == "https://github.com/team/repo/commit/abc")
    try await repo.sh("remote", "set-url", "origin", "/local/path")
    #expect(await refused { _ = try await remoteCommitPage(repo.git, hash: "abc") } == "Cannot build a web address from the URL of remote origin.")
  }
}
