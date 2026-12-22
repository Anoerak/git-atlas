import Foundation

// The empty tree is the base for a root commit; asking git keeps this right for sha256 repositories.
func emptyTree(_ git: GitRunner) async throws -> String {
  try await git.run(["hash-object", "-t", "tree", "--stdin"], stdin: "").trimmingCharacters(in: .whitespacesAndNewlines)
}

private let diffFlags = ["-z", "-M", "--no-color", "--no-ext-diff"]

// `revisions` are the arguments git diff takes: one revision for the working tree, `a b`, or `a...b`.
func readDiffFiles(_ git: GitRunner, _ revisions: [String]) async throws -> [FileChange] {
  async let names = git.run(["diff", "--name-status"] + diffFlags + revisions + ["--"])
  async let stats = git.run(["diff", "--numstat"] + diffFlags + revisions + ["--"])
  return withStats(parseNameStatus(try await names), parseNumstat(try await stats))
}

public func readCommit(_ git: GitRunner, hash: String) async throws -> CommitView {
  let text = try await git.run(["log", "-1", "-z", "--no-color", "--format=\(detailFormat)", hash, "--"])
  guard let detail = parseDetail(text) else { throw GitError(args: ["log"], stderr: "fatal: Commit \(hash) was not found.", stdout: "", code: 1) }
  let base: String
  if let first = detail.parents.first { base = first } else { base = try await emptyTree(git) }
  return CommitView(detail: detail, files: try await readDiffFiles(git, [base, hash]), authorAvatar: avatarKey(detail.authorEmail))
}
