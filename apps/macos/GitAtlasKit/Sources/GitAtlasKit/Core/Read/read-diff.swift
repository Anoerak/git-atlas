import Foundation

private let maxWorktreeBytes = 2 * 1024 * 1024
private let diffArgs = ["-c", "core.quotepath=off"]
private let diffFlags = ["--no-color", "--no-ext-diff", "--no-textconv", "-M"]

// The diff of one file, between the sides the VS Code extension compares: a commit against its first parent, the index against HEAD,
// the working tree against the index. An untracked file and a conflicted one are read from the working tree, since git has no
// two-sided diff for them.
public func readDiff(_ git: GitRunner, _ target: DiffTarget) async throws -> FileDiff {
  let file = target.file
  let paths = [file.oldPath, file.path].compactMap { $0 }.reduce(into: [String]()) { if !$0.contains($1) { $0.append($1) } }
  let text: String
  switch target {
  case .untracked: return readWorktreeFile(git, file, conflicted: false)
  case .conflicted: return readWorktreeFile(git, file, conflicted: true)
  case .staged: text = try await git.run(diffArgs + ["diff"] + diffFlags + ["--cached", "--"] + paths)
  case .unstaged: text = try await git.run(diffArgs + ["diff"] + diffFlags + ["--"] + paths)
  case .compare(let base, let target, let mode, _): text = try await git.run(diffArgs + ["diff"] + diffFlags + diffRevisions(base, target, mode) + ["--"] + paths)
  case .commit(let hash, let parent, _):
    text = try await git.run(diffArgs + (parent.map { ["diff"] + diffFlags + [$0, hash, "--"] } ?? ["show", "--format=", "--root"] + diffFlags + [hash, "--"]) + paths)
  }
  return parseDiff(text, path: file.path, oldPath: file.oldPath)
}

private func readWorktreeFile(_ git: GitRunner, _ file: FileChange, conflicted: Bool) -> FileDiff {
  var diff = FileDiff(path: file.path)
  let path = URL(fileURLWithPath: git.cwd).appendingPathComponent(file.path).path
  var folder: ObjCBool = false
  guard FileManager.default.fileExists(atPath: path, isDirectory: &folder) else {
    diff.note = String(localized: "The file is not in the working tree", bundle: .module)
    return diff
  }
  if folder.boolValue {
    diff.note = String(localized: "A folder", bundle: .module)
    return diff
  }
  let size = ((try? FileManager.default.attributesOfItem(atPath: path))?[.size] as? NSNumber)?.intValue ?? 0
  guard size <= maxWorktreeBytes else {
    diff.note = String(localized: "File too large to show", bundle: .module)
    return diff
  }
  guard let data = FileManager.default.contents(atPath: path) else {
    diff.note = String(localized: "The file cannot be read", bundle: .module)
    return diff
  }
  if data.prefix(8000).contains(0) {
    diff.binary = true
    diff.note = String(localized: "Binary file, not shown", bundle: .module)
    return diff
  }
  let text = String(decoding: data, as: UTF8.self)
  var lines = text.split(separator: "\n", omittingEmptySubsequences: false)
  if text.hasSuffix("\n") { lines.removeLast() }
  guard !text.isEmpty else {
    diff.note = String(localized: "Empty file", bundle: .module)
    return diff
  }
  diff.truncated = lines.count > maxDiffLines
  let kept = lines.prefix(maxDiffLines)
  let rows = kept.enumerated().map { index, line -> DiffLine in
    let marker = conflicted && isConflictMarker(line)
    return DiffLine(kind: conflicted ? (marker ? .conflict : .context) : .added, oldNumber: nil, newNumber: index + 1, text: String(line))
  }
  if !conflicted { diff.additions = lines.count }
  let header = conflicted ? String(localized: "Working tree file, with its conflict markers", bundle: .module) : String(localized: "New file, \(lines.count) lines", bundle: .module)
  diff.hunks = [DiffHunk(header: header, section: "", lines: rows)]
  return diff
}

private func isConflictMarker(_ line: Substring) -> Bool {
  for marker in ["<<<<<<<", "|||||||", ">>>>>>>"] where line.hasPrefix(marker) && (line.count == 7 || line.dropFirst(7).first == " ") { return true }
  return line == "======="
}
