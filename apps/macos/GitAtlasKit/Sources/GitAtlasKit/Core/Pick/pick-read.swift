import Foundation

private extension String { var tidy: String { trimmingCharacters(in: .whitespacesAndNewlines) } }

private func isAncestor(_ git: GitRunner, _ hash: String, of ref: String) async -> Bool {
  await git.probe(["merge-base", "--is-ancestor", hash, ref]) != nil
}

// The parent the commit is applied against (the empty tree for a root commit) and whether it is a merge.
private func parentInfo(_ git: GitRunner, _ hash: String) async throws -> (parent: String, merge: Bool) {
  let parents = try await git.run(["rev-list", "--parents", "-n", "1", hash, "--"]).tidy.split(separator: " ").dropFirst()
  return (try await parentOf(git, hash), parents.count > 1)
}

private func reasonFor(_ git: GitRunner, path: String, target: String, changes: [FileChange]) async -> String {
  if changes.first(where: { $0.path == path })?.status == .D { return String(localized: "deleted here, changed on \(target)", bundle: .module) }
  return await git.probe(["cat-file", "-e", "\(target):\(path)"]) == nil ? String(localized: "edited here, missing on \(target)", bundle: .module) : String(localized: "changed on both sides", bundle: .module)
}

// When a file is missing on the target, the commit that creates it is usually the one that has to go first.
private func creatorNote(_ git: GitRunner, hash: String, target: String, path: String) async -> String? {
  guard let creator = await git.probe(["log", "-1", "--diff-filter=A", "--format=%H", hash, "--", path])?.tidy, !creator.isEmpty, creator != hash,
    !(await isAncestor(git, creator, of: target)) else { return nil }
  return String(localized: "The file is created by \(shortHash(creator)), which \(target) does not have either", bundle: .module)
}

// What putting `hash` on the local branch `target` would do, worked out on a copy.
public func readPickPlan(_ git: GitRunner, hash: String, target: String) async throws -> PickPlan {
  async let message = git.run(["show", "-s", "--format=%B", hash, "--"])
  async let subject = git.run(["show", "-s", "--format=%s", hash, "--"])
  async let tip = git.run(["rev-parse", "--verify", "refs/heads/\(target)"])
  async let head = currentBranch(git)
  async let has = isAncestor(git, hash, of: target)
  async let parents = parentInfo(git, hash)
  async let status = readStatus(git)
  let (parent, merge) = try await parents
  let targetTip = try await tip.tidy
  let alreadyHas = await has
  let changes = try await readDiffFiles(git, [parent, hash])
  let trial = alreadyHas ? PickTrial(supported: true, conflicts: [], error: nil, tree: nil) : try await tryPick(git, parent: parent, target: target, hash: hash)
  let empty: Bool
  if let tree = trial.tree { empty = tree == (try await git.run(["rev-parse", "\(targetTip)^{tree}"])).tidy } else { empty = false }
  let bad = Set(trial.conflicts)
  var files: [PickFile] = []
  for change in changes {
    let conflict = bad.contains(change.path) ? await reasonFor(git, path: change.path, target: target, changes: changes) : nil
    files.append(PickFile(path: change.path, additions: change.additions, deletions: change.deletions, conflict: conflict))
  }
  files = files.filter { $0.conflict != nil } + files.filter { $0.conflict == nil }
  let missing = files.first { $0.conflict == String(localized: "edited here, missing on \(target)", bundle: .module) }
  let note = if let missing { await creatorNote(git, hash: hash, target: target, path: missing.path) } else { String?.none }
  let state = try await status
  return PickPlan(
    supported: trial.supported, conflicts: trial.conflicts, error: trial.error, tree: trial.tree, hash: hash, subject: try await subject.tidy,
    message: try await message, merge: merge, target: target, targetTip: targetTip, current: await head == target, alreadyHas: alreadyHas, empty: empty,
    files: files, note: note, uncommitted: state.staged.count + state.changed.count + state.untracked.count + state.conflicted.count)
}
