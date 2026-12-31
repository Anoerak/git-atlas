import Foundation

// A file to throw away: what is lost depends on how git knows it.
public struct DiscardTarget: Equatable, Sendable {
  public var path: String
  public var untracked: Bool
  // Added with "git add -N", or the new name of such a rename: there is no content to go back to, so it is deleted.
  public var added: Bool
  // The name a renamed file goes back to.
  public var oldPath: String?

  public init(path: String, untracked: Bool = false, added: Bool = false, oldPath: String? = nil) {
    self.path = path
    self.untracked = untracked
    self.added = added
    self.oldPath = oldPath
  }

  // A file of the Changes or the Untracked group. In the working tree only "git add -N" makes git report A, R or C.
  public init(_ file: FileChange, untracked: Bool) {
    self.init(path: file.path, untracked: untracked,
              added: !untracked && [.A, .R, .C].contains(file.status),
              oldPath: !untracked && file.status == .R ? file.oldPath : nil)
  }
}

private let literal = ["GIT_LITERAL_PATHSPECS": "1"]
private let cleanChunk = 100

// The names come from git's own status, but a path that leaves the repository or names git's folder is never touched.
private func pathProblem(_ path: String) -> String? {
  if path.isEmpty || path.contains("\0") { return String(localized: "A file has no usable name", bundle: .module) }
  let parts = path.split(separator: "/")
  if path.hasPrefix("/") || parts.contains(where: { $0 == ".." || $0.lowercased() == ".git" }) {
    return String(localized: "A file outside the repository, or inside git's own folder, is not touched", bundle: .module)
  }
  return nil
}

// The names go on stdin, separated by NUL: no limit on arguments, and no name is taken for an option or a pattern.
private func withPaths(_ git: GitRunner, _ verb: [String], _ paths: [String]) async throws {
  guard !paths.isEmpty else { return }
  _ = try await git.run(verb + ["--pathspec-from-file=-", "--pathspec-file-nul"], stdin: paths.joined(separator: "\0"), env: literal)
}

// Nil when nothing is there. A link is not a folder.
private func isFolder(_ root: String, _ path: String) -> Bool? {
  let attributes = try? FileManager.default.attributesOfItem(atPath: (root as NSString).appendingPathComponent(path))
  return (attributes?[.type] as? FileAttributeType).map { $0 == .typeDirectory }
}

// What restoring a name would delete and git has no copy of: a folder at the name, or a file where one of its folders was.
private func inTheWay(_ root: String, _ path: String) -> (at: String, folder: Bool)? {
  let parts = path.split(separator: "/")
  for depth in parts.indices {
    let at = parts[...depth].joined(separator: "/")
    guard let folder = isFolder(root, at) else { return nil }
    if depth == parts.count - 1 { return folder ? (at, true) : nil }
    if !folder { return (at, false) }
  }
  return nil
}

// Everything is looked at before anything is touched.
private func refuseToDeleteMore(_ git: GitRunner, restored: [String], added: [String], untracked: [String]) async throws {
  func changed(_ at: String, _ folder: Bool) -> ActionRefused {
    ActionRefused(message: folder
    ? String(localized: "Nothing was discarded: \(at) is a folder now. Look at it again before discarding.", bundle: .module)
    : String(localized: "Nothing was discarded: \(at) is a file now. Look at it again before discarding.", bundle: .module))
  }
  // "git rm" follows a link that took a folder's place, also out of the repository.
  for path in added {
    if let found = inTheWay(git.cwd, path) { throw changed(found.at, found.folder) }
  }
  var submodules: Set<Substring>?
  for path in restored {
    guard let found = inTheWay(git.cwd, path) else { continue }
    if found.folder {
      // A submodule is a folder by nature, and restoring it deletes nothing.
      if submodules == nil {
        let entries = try await git.run(["ls-files", "--stage", "-z"]).split(separator: "\0").filter { $0.hasPrefix("160000 ") }
        submodules = Set(entries.compactMap { $0.split(separator: "\t", maxSplits: 1).last })
      }
      if submodules?.contains(Substring(path)) == true { continue }
    }
    throw ActionRefused(message: found.folder
      ? String(localized: "Nothing was discarded: restoring \(path) would delete the folder now at \(found.at). Move it first.", bundle: .module)
      : String(localized: "Nothing was discarded: restoring \(path) would delete the file now at \(found.at). Move it first.", bundle: .module))
  }
  // "git clean" given a folder's name empties it. A name ending in a slash is a repository of its own, which clean leaves alone.
  for path in untracked where !path.hasSuffix("/") && isFolder(git.cwd, path) == true {
    throw changed(path, true)
  }
}

// Puts the tracked files back as the index has them (what is staged stays staged) and deletes the new ones. Nothing can be undone.
public func discard(_ git: GitRunner, targets: [DiscardTarget]) async throws {
  for path in targets.flatMap({ [$0.path, $0.oldPath].compactMap { $0 } }) {
    if let problem = pathProblem(path) { throw ActionRefused(message: "\(problem): \(path)") }
  }
  let restored = targets.filter { !$0.added && !$0.untracked }.map(\.path) + targets.compactMap(\.oldPath)
  let added = targets.filter(\.added).map(\.path)
  let untracked = targets.filter(\.untracked).map(\.path)
  try await refuseToDeleteMore(git, restored: restored, added: added, untracked: untracked)
  // "git checkout" would empty a file added with "git add -N" and keep it listed, so git removes those itself.
  try await withPaths(git, ["rm", "-f", "-q"], added)
  try await withPaths(git, ["checkout", "-q"], restored)
  // "git clean" cannot read names from stdin.
  for start in stride(from: 0, to: untracked.count, by: cleanChunk) {
    _ = try await git.run(["clean", "-f", "-q", "--"] + untracked[start..<min(start + cleanChunk, untracked.count)], env: literal)
  }
}
