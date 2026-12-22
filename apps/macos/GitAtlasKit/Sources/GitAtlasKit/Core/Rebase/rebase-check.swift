import Foundation

private let noMergeBaseOption: Int32 = 129

struct PickTrial {
  var supported = true
  var conflicts: [String] = []
  var error: String?
  // The tree of the result when it applies cleanly.
  var tree: String?
}

// The parent the commit is applied against, or the empty tree for a root commit.
func parentOf(_ git: GitRunner, _ hash: String) async throws -> String {
  let parents = try await git.run(["rev-list", "--parents", "-n", "1", hash, "--"]).trimmingCharacters(in: .whitespacesAndNewlines).components(separatedBy: " ").dropFirst()
  if let first = parents.first { return first }
  return try await emptyTree(git)
}

// Builds the result of the pick as a tree object without touching the index, the work tree or any ref.
func tryPick(_ git: GitRunner, parent: String, target: String, hash: String) async throws -> PickTrial {
  do {
    let output = try await git.run(["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", "--merge-base=\(parent)", target, hash])
    let tree = output.components(separatedBy: "\0").first?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
    return PickTrial(tree: tree.isEmpty ? nil : tree)
  } catch let error as GitError {
    if error.code == noMergeBaseOption { return PickTrial(supported: false) }
    if error.code == 1, let conflicts = parseConflicts(error.stdout) { return PickTrial(conflicts: conflicts) }
    var text = error.message
    for prefix in ["fatal: ", "merge-tree: "] where text.hasPrefix(prefix) { text = String(text.dropFirst(prefix.count)) }
    return PickTrial(error: text)
  }
}

// The commits made while checking are never reachable from a ref, so git collects them later.
private let checkIdentity = ["GIT_AUTHOR_NAME": "Git Atlas", "GIT_AUTHOR_EMAIL": "atlas@localhost", "GIT_COMMITTER_NAME": "Git Atlas", "GIT_COMMITTER_EMAIL": "atlas@localhost"]

private func commitTree(_ git: GitRunner, tree: String, parent: String) async throws -> String {
  try await git.run(["commit-tree", tree, "-p", parent, "-m", "git-atlas rebase check"], env: checkIdentity).trimmingCharacters(in: .whitespacesAndNewlines)
}

// Replays the plan on a copy the way git would, one commit at a time with `merge-tree`, and says where it would stop.
// Nothing in the work tree, the index or any ref is touched.
public func checkRebase(_ git: GitRunner, onto: String, steps: [PlanStep]) async throws -> RebaseCheck {
  var done: [StepCheck] = []
  var tip = onto
  // The parent of the commit built last, which a squash keeps.
  var tipParent: String?
  var stopped = false
  var error: String?

  for step in steps {
    if step.action == .drop {
      done.append(StepCheck(hash: step.hash, state: .skipped, files: []))
      continue
    }
    if stopped {
      done.append(StepCheck(hash: step.hash, state: .unchecked, files: []))
      continue
    }
    let trial = try await tryPick(git, parent: try await parentOf(git, step.hash), target: tip, hash: step.hash)
    if !trial.supported { return RebaseCheck(supported: false, steps: [], error: nil) }
    guard trial.error == nil, trial.conflicts.isEmpty, let tree = trial.tree else {
      stopped = true
      error = trial.error
      done.append(StepCheck(hash: step.hash, state: trial.error != nil ? .unchecked : .conflict, files: trial.conflicts))
      continue
    }
    done.append(StepCheck(hash: step.hash, state: .ok, files: []))
    let melting = melts(step.action) && tipParent != nil
    let base = melting ? tipParent! : tip
    if !melting { tipParent = tip }
    tip = try await commitTree(git, tree: tree, parent: base)
  }
  return RebaseCheck(supported: true, steps: done, error: error)
}
