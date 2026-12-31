import Foundation

// The app looks for this in what a cherry-pick says, to show it when the commit landed but the branch could not be checked out.
public let pickCheckoutFailed = String(localized: "It could not be checked out:", bundle: .module)

// The author of the original commit, so the copy keeps its name and date; the committer is whoever does this.
private func authorEnv(_ git: GitRunner, _ hash: String) async throws -> [String: String] {
  let parts = try await git.run(["show", "-s", "--format=%an%x1f%ae%x1f%aI", hash, "--"]).trimmingCharacters(in: .newlines).components(separatedBy: "\u{1f}")
  func part(_ index: Int) -> String { index < parts.count ? parts[index] : "" }
  return ["GIT_AUTHOR_NAME": part(0), "GIT_AUTHOR_EMAIL": part(1), "GIT_AUTHOR_DATE": part(2)]
}

// Puts a commit on another branch without checking it out: the result is built as a tree on a copy, committed on top of the
// branch and the branch ref is moved to it. Nothing in the work tree or the index is touched.
@discardableResult
public func pickOnto(_ git: GitRunner, hash: String, target: String, record: Bool, checkout: Bool) async throws -> String {
  let plan = try await readPickPlan(git, hash: hash, target: target)
  if plan.alreadyHas { throw ActionRefused(message: String(localized: "\(target) already has \(shortHash(hash)).", bundle: .module)) }
  if plan.empty && !plan.current { throw ActionRefused(message: String(localized: "\(target) already has this change, so there is nothing to add.", bundle: .module)) }
  if plan.current {
    try await guardConflicts(String(localized: "Cherry-pick stopped on conflicts.", bundle: .module)) {
      _ = try await git.run(["cherry-pick"] + (record ? ["-x"] : []) + (plan.merge ? ["-m", "1"] : []) + [hash], timeout: 0)
    }
    return String(localized: "Put \(shortHash(hash)) on \(target).", bundle: .module)
  }
  if !plan.supported { throw ActionRefused(message: noMergeTreeNote) }
  if let error = plan.error { throw ActionRefused(message: error) }
  if !plan.conflicts.isEmpty { throw ActionRefused(message: String(localized: "\(conflictHeading(plan.conflicts.count)). Check out \(target) and cherry-pick there.", bundle: .module)) }
  let parent = try await parentOf(git, hash)
  let tree = try await git.run(["merge-tree", "--write-tree", "--no-messages", "--merge-base=\(parent)", target, hash])
    .components(separatedBy: "\n")[0].trimmingCharacters(in: .whitespacesAndNewlines)
  let created = try await git.run(["commit-tree", tree, "-p", plan.targetTip, "-F", "-"], stdin: pickMessage(plan.message, hash: hash, record: record) + "\n", env: try await authorEnv(git, hash))
    .trimmingCharacters(in: .whitespacesAndNewlines)
  _ = try await git.run(["update-ref", "-m", "cherry-pick: \(plan.subject)", "refs/heads/\(target)", created, plan.targetTip])
  let done = String(localized: "Put \(shortHash(hash)) on \(target) as \(shortHash(created)).", bundle: .module)
  guard checkout else { return done }
  do {
    _ = try await git.run(["checkout", target, "--"])
    return done
  } catch let error as GitError {
    return "\(done) \(pickCheckoutFailed) \(error.message)"
  }
}
