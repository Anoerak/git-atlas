import Foundation

private let markers: [(OperationKind, String)] = [
  (.rebase, "rebase-merge"),
  (.rebase, "rebase-apply"),
  (.merge, "MERGE_HEAD"),
  (.cherryPick, "CHERRY_PICK_HEAD"),
  (.revert, "REVERT_HEAD"),
]

func absoluteGitDir(_ git: GitRunner) async -> String? {
  let dir = await git.probe(["rev-parse", "--absolute-git-dir"])?.trimmingCharacters(in: .whitespacesAndNewlines)
  return dir?.isEmpty == false ? dir : nil
}

// Which operation git stopped in, from the marker files it keeps in the repository.
func readOperation(_ git: GitRunner) async -> OperationKind? {
  guard let gitDir = await absoluteGitDir(git) else { return nil }
  return markers.first { FileManager.default.fileExists(atPath: "\(gitDir)/\($0.1)") }?.0
}
