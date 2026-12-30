import Foundation

private let mainNames: Set<String> = ["main", "master", "develop", "development", "dev", "trunk", "stable", "production", "prod", "staging"]

func isMainName(_ name: String, baseName: String?) -> Bool { name == baseName || mainNames.contains(name) }

// Branches that Git Atlas will not delete from the health dialog. `name` is the branch name without its remote.
func protectedReason(name: String, current: Bool, otherWorktree: Bool, baseName: String?) -> String? {
  if current { return "Checked out here" }
  if otherWorktree { return "Checked out in another worktree" }
  if isMainName(name, baseName: baseName) { return "Main branch" }
  if name.hasPrefix("release/") { return "Release branch" }
  return nil
}

// The local name of the main branch: "main" for origin/main, and a local branch name as it is.
func baseName(of base: String?, remoteNames: [String]) -> String? {
  guard let base else { return nil }
  return splitRemote(base, remoteNames: remoteNames)?.branch ?? base
}
