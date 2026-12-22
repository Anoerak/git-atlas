import Foundation

// What inside .git says that the repository changed. Everything else there (objects, logs, hooks, lock files, the
// editor's message file) is noise that git writes while it works, and objects alone would drown the rest.
private let gitStateNames: Set<String> = [
  "HEAD", "index", "refs", "packed-refs", "config", "shallow", "FETCH_HEAD",
  "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply",
]

// `gitDir` and `path` are both real paths, so a folder reached through a symlink still matches.
func isRelevantChange(_ path: String, gitDir: String) -> Bool {
  if path.hasSuffix(".lock") { return false }
  let prefix = gitDir + "/"
  if path.hasPrefix(prefix) {
    let name = path.dropFirst(prefix.count).prefix { $0 != "/" }
    return gitStateNames.contains(String(name))
  }
  if path == gitDir { return false }
  // A repository inside this work tree, such as a submodule's .git, is not this repository's state.
  return !path.contains("/.git/") && !path.hasSuffix("/.git")
}
