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
  if path.isEmpty || path.contains("\0") { return "A file has no usable name" }
  let parts = path.split(separator: "/")
  if path.hasPrefix("/") || parts.contains(where: { $0 == ".." || $0.lowercased() == ".git" }) {
    return "A file outside the repository, or inside git's own folder, is not touched"
  }
  return nil
}

// The names go on stdin, separated by NUL: no limit on arguments, and no name is taken for an option or a pattern.
private func withPaths(_ git: GitRunner, _ verb: [String], _ paths: [String]) async throws {
  guard !paths.isEmpty else { return }
  _ = try await git.run(verb + ["--pathspec-from-file=-", "--pathspec-file-nul"], stdin: paths.joined(separator: "\0"), env: literal)
}

// Puts the tracked files back as the index has them (what is staged stays staged) and deletes the new ones. Nothing can be undone.
public func discard(_ git: GitRunner, targets: [DiscardTarget]) async throws {
  for path in targets.flatMap({ [$0.path, $0.oldPath].compactMap { $0 } }) {
    if let problem = pathProblem(path) { throw ActionRefused(message: "\(problem): \(path)") }
  }
  // "git checkout" would empty a file added with "git add -N" and keep it listed, so git removes those itself.
  try await withPaths(git, ["rm", "-f", "-q"], targets.filter(\.added).map(\.path))
  try await withPaths(git, ["checkout", "-q"], targets.filter { !$0.added && !$0.untracked }.map(\.path) + targets.compactMap(\.oldPath))
  let untracked = targets.filter(\.untracked).map(\.path)
  // "git clean" cannot read names from stdin.
  for start in stride(from: 0, to: untracked.count, by: cleanChunk) {
    _ = try await git.run(["clean", "-f", "-q", "--"] + untracked[start..<min(start + cleanChunk, untracked.count)], env: literal)
  }
}
