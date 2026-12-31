import Foundation

public struct LeftOutFile: Equatable, Sendable {
  public var file: FileChange
  public var reason: LeftOutReason
}

public struct StagedChanges: Sendable {
  public var files: [FileChange]
  // The files whose changes are sent, and the ones that are not, with the reason.
  public var included: [FileChange]
  public var leftOut: [LeftOutFile]
  public var patches: [FilePatch]
  public var recent: [String]
  public var branch: String?
  // The message of the commit being amended; nil for a new commit.
  public var amending: String?
}

private let maxPaths = 300

// What goes into the commit: the index against HEAD, or against the parent of HEAD when the last commit is being amended.
func diffBase(_ git: GitRunner, amend: Bool) async throws -> [String] {
  if !amend { return ["--cached"] }
  let parent = (await git.probe(["rev-parse", "--verify", "-q", "HEAD^"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
  return ["--cached", parent.isEmpty ? try await emptyTree(git) : parent]
}

private func paths(_ files: [FileChange]) -> [String] { files.flatMap { file in file.oldPath.map { [file.path, $0] } ?? [file.path] } }

public func readStagedChanges(_ git: GitRunner, amend: Bool) async throws -> StagedChanges {
  let base = try await diffBase(git, amend: amend)
  let files = try await readDiffFiles(git, base)
  var leftOut = files.compactMap { file in leftOutReason(file.path).map { LeftOutFile(file: file, reason: $0) } }
  var included = Array(files.filter { file in !leftOut.contains { $0.file == file } }.prefix(maxPaths))
  let asked = included
  async let diff = asked.isEmpty ? "" : git.run(["--literal-pathspecs", "diff", "--no-color", "--no-ext-diff", "-M", "-U2"] + base + ["--"] + paths(asked))
  async let recent = git.probe(["log", "--max-count=\(recentSubjectCount)", "--format=%s"])
  async let branch = git.probe(["symbolic-ref", "--short", "-q", "HEAD"])
  async let message = amend ? git.probe(["log", "-1", "--format=%B"]) : nil
  let amending = await message?.trimmingCharacters(in: .whitespacesAndNewlines)
  // A key or token anywhere in a file's patch keeps that patch here, whatever the file is called.
  let all = splitPatch(try await diff)
  let held = all.filter { patchHoldsSecret($0.patch) }
  let secret = included.filter { file in held.contains { $0.header.hasSuffix("b/\(file.path)") } }
  included.removeAll { secret.contains($0) }
  leftOut += secret.map { LeftOutFile(file: $0, reason: .secret) }
  let branchName = (await branch)?.trimmingCharacters(in: .whitespacesAndNewlines)
  return StagedChanges(
    files: files,
    included: included,
    leftOut: leftOut,
    patches: all.filter { !held.contains($0) },
    recent: ((await recent) ?? "").split(separator: "\n", omittingEmptySubsequences: true).map(String.init),
    branch: branchName?.isEmpty == false ? branchName : nil,
    amending: amending)
}
