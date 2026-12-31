import Foundation

private let mainNames: Set<String> = ["main", "master", "develop", "development", "dev", "trunk", "stable", "production", "prod", "staging"]

func isMainName(_ name: String, baseName: String?) -> Bool { name == baseName || mainNames.contains(name) }

// Branches that Git Atlas will not delete from the health dialog. `name` is the branch name without its remote.
func protectedReason(name: String, current: Bool, otherWorktree: Bool, baseName: String?) -> String? {
  if current { return String(localized: "Checked out here", bundle: .module) }
  if otherWorktree { return String(localized: "Checked out in another worktree", bundle: .module) }
  if isMainName(name, baseName: baseName) { return String(localized: "Main branch", bundle: .module) }
  if name.hasPrefix("release/") { return String(localized: "Release branch", bundle: .module) }
  return nil
}

// The local name of the main branch: "main" for origin/main, and a local branch name as it is.
func baseName(of base: String?, remoteNames: [String]) -> String? {
  guard let base else { return nil }
  return splitRemote(base, remoteNames: remoteNames)?.branch ?? base
}
