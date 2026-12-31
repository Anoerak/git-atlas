import Foundation

public enum MergeMode: Sendable { case fastForward, noFastForward }
public enum ResetMode: String, Sendable { case soft, mixed, hard }

public func merge(_ git: GitRunner, ref: String, mode: MergeMode = .fastForward) async throws {
  _ = try await requireBranch(git, String(localized: "Check out a branch before merging.", bundle: .module))
  try await guardConflicts(String(localized: "Merge stopped on conflicts.", bundle: .module)) {
    _ = try await git.run(["merge", "--no-edit"] + (mode == .noFastForward ? ["--no-ff"] : []) + [ref, "--"], timeout: 0)
  }
}

public func rebase(_ git: GitRunner, onto: String) async throws {
  _ = try await requireBranch(git, String(localized: "Check out a branch before rebasing.", bundle: .module))
  try await guardConflicts(String(localized: "Rebase stopped on conflicts.", bundle: .module)) { _ = try await git.run(["rebase", onto, "--"], timeout: 0) }
}

// A merge commit has two parents; the changes are taken relative to the first.
public func cherryPick(_ git: GitRunner, hash: String, isMerge: Bool) async throws {
  try await guardConflicts(String(localized: "Cherry-pick stopped on conflicts.", bundle: .module)) { _ = try await git.run(["cherry-pick"] + (isMerge ? ["-m", "1"] : []) + [hash], timeout: 0) }
}

public func revert(_ git: GitRunner, hash: String, isMerge: Bool) async throws {
  try await guardConflicts(String(localized: "Revert stopped on conflicts.", bundle: .module)) { _ = try await git.run(["revert", "--no-edit"] + (isMerge ? ["-m", "1"] : []) + [hash], timeout: 0) }
}

public func reset(_ git: GitRunner, hash: String, mode: ResetMode) async throws {
  _ = try await requireBranch(git, String(localized: "Check out a branch before resetting.", bundle: .module))
  _ = try await git.run(["reset", "--\(mode.rawValue)", hash, "--"])
}

// Undoes the newest move of HEAD. The reflog is the only record it relies on. Returns a note when the branch it went back to is gone.
@discardableResult
public func applyUndo(_ git: GitRunner, plan: UndoPlan) async throws -> String? {
  try await guardNoOperation(git)
  var note: String?
  try await explainLocalChanges {
    if plan.mode != .checkout {
      _ = try await git.run(["reset", "--\(plan.mode.rawValue)", plan.hash, "--"])
    } else if let branch = plan.ref, await git.probe(["rev-parse", "--verify", "-q", "refs/heads/\(branch)"]) != nil {
      _ = try await git.run(["checkout", branch, "--"])
    } else {
      _ = try await git.run(["checkout", "--detach", plan.hash, "--"])
      if let branch = plan.ref { note = String(localized: "\(branch) no longer exists, so HEAD is detached at \(shortHash(plan.hash)).", bundle: .module) }
    }
  }
  return note
}

public struct RestorePlan: Sendable, Equatable {
  public var branch: String
  public var hash: String
  // Commits that leave the branch.
  public var leaving: Int

  public var detail: String {
    let moves = leaving == 0 ? String(localized: "\(branch) moves forward to \(shortHash(hash)).", bundle: .module) : String(localized: "\(leaving) commits leave \(branch) and stay in the reflog for a while.", bundle: .module)
    return String(localized: "\(moves) Files are put back too. Uncommitted changes are kept, and if they would be overwritten git stops and nothing changes.", bundle: .module)
  }
}

// What putting the checked-out branch back to a commit the reflog remembers would do, for the confirmation.
public func planRestore(_ git: GitRunner, hash: String) async throws -> RestorePlan {
  try await guardNoOperation(git)
  let branch = try await requireBranch(git, String(localized: "Check out a branch before restoring it.", bundle: .module))
  let leaving = Int((await git.probe(["rev-list", "--count", "\(hash)..HEAD", "--"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "") ?? 0
  return RestorePlan(branch: branch, hash: hash, leaving: leaving)
}

public func restore(_ git: GitRunner, hash: String) async throws {
  try await explainLocalChanges { _ = try await git.run(["reset", "--keep", hash, "--"]) }
}
