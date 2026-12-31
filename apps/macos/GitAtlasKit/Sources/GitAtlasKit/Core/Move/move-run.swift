import Foundation

// Moves a local branch to a commit. The dialog has shown what changes and asked; this only refuses what cannot be done safely.
@discardableResult
public func moveBranch(_ git: GitRunner, branch: String, hash: String) async throws -> String {
  let plan = try await readMovePlan(git, branch: branch, to: hash)
  if plan.kind == .same { throw ActionRefused(message: String(localized: "\(branch) is already at \(shortHash(plan.to)).", bundle: .module)) }
  if isBlocked(plan) {
    throw ActionRefused(message: String(localized: "\(branch) is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.", bundle: .module))
  }
  if plan.current {
    try await guardConflicts(String(localized: "Move stopped on conflicts.", bundle: .module)) { _ = try await git.run(["merge", "--ff-only", plan.to, "--"], timeout: 0) }
  } else {
    _ = try await git.run(["update-ref", "-m", "Git Atlas: move \(branch) to \(shortHash(plan.to))", "refs/heads/\(branch)", plan.to, plan.from])
  }
  return String(localized: "Moved \(branch) to \(shortHash(plan.to)).", bundle: .module)
}
