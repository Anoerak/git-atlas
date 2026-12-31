import Foundation

public enum PullOutcome: Equatable, Sendable {
  case done
  // Both sides have new commits and pull.rebase is not set: the caller asks how to combine them, then calls `combineWithUpstream`.
  case diverged
}

public enum PushOutcome: Equatable, Sendable {
  case done
  // No upstream and several remotes: the caller asks which one, then calls `publish`.
  case needsRemote([String])
  // Rejected because this branch was rewritten (rebase, reset): only a force push publishes it, after a confirmation.
  case rewritten
}

public enum CombineHow: String, Sendable, CaseIterable { case merge = "Merge", rebase = "Rebase" }

private let noPrompt = ["GIT_TERMINAL_PROMPT": "0"]

public func upstreamOf(_ git: GitRunner) async -> String? {
  let name = await git.probe(["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"])?.trimmingCharacters(in: .whitespacesAndNewlines)
  return name?.isEmpty == false ? name : nil
}

private func said(_ error: GitError, _ pattern: String) -> Bool {
  "\(error.stderr)\n\(error.stdout)".range(of: pattern, options: [.regularExpression, .caseInsensitive]) != nil
}

public func pull(_ git: GitRunner) async throws -> PullOutcome {
  let branch = try await requireBranch(git, String(localized: "Check out a branch before pulling.", bundle: .module))
  guard await upstreamOf(git) != nil else {
    throw ActionRefused(message: String(localized: "\(branch) has no upstream branch, so there is nothing to pull. Push it first to publish it.", bundle: .module))
  }
  do {
    try await guardConflicts(String(localized: "Pull stopped on conflicts.", bundle: .module)) { _ = try await git.run(["pull"], timeout: 0, env: noPrompt) }
    return .done
  } catch let error as GitError where said(error, "divergent branches|reconcile") {
    return .diverged
  }
}

// The fetch of the failed pull already brought the remote commits in, so combining them is local.
public func combineWithUpstream(_ git: GitRunner, how: CombineHow) async throws {
  let args = how == .merge ? ["merge", "--no-edit", "@{u}", "--"] : ["rebase", "@{u}", "--"]
  try await guardConflicts(String(localized: "Pull stopped on conflicts.", bundle: .module)) { _ = try await git.run(args, timeout: 0) }
}

// The upstream's tip is a commit this branch used to point at and is not in it any more: the history was rewritten here by a rebase or
// a reset. A branch that merely fell behind still has that tip below it.
func rewrittenSincePush(_ git: GitRunner, branch: String) async -> Bool {
  guard let tip = await git.probe(["rev-parse", "--verify", "--quiet", "@{u}"])?.trimmingCharacters(in: .whitespacesAndNewlines), !tip.isEmpty else { return false }
  if await git.probe(["merge-base", "--is-ancestor", tip, "HEAD"]) != nil { return false }
  return (await git.probe(["rev-list", "--walk-reflogs", "refs/heads/\(branch)"]))?.components(separatedBy: "\n").contains(tip) ?? false
}

public func push(_ git: GitRunner) async throws -> PushOutcome {
  let branch = try await requireBranch(git, String(localized: "Check out a branch before pushing.", bundle: .module))
  if await upstreamOf(git) != nil {
    do {
      _ = try await git.run(["push"], timeout: 0, env: noPrompt)
    } catch let error as GitError where said(error, "(?m)^\\s*!\\s+\\[rejected\\]") {
      if await rewrittenSincePush(git, branch: branch) { return .rewritten }
      throw ActionRefused(message: String(localized: "The remote has commits you do not have. Pull first, then push again.", bundle: .module))
    }
    return .done
  }
  let remotes = await listRemotes(git)
  switch remotes.count {
  case 0: throw ActionRefused(message: String(localized: "This repository has no remote.", bundle: .module))
  case 1:
    try await publish(git, remote: remotes[0])
    return .done
  default: return .needsRemote(remotes)
  }
}

public func publish(_ git: GitRunner, remote: String) async throws {
  let branch = try await requireBranch(git, String(localized: "Check out a branch before pushing.", bundle: .module))
  _ = try await git.run(["push", "--set-upstream", remote, branch], timeout: 0, env: noPrompt)
}

// Refuses if somebody else pushed since the last fetch.
public func forcePushWithLease(_ git: GitRunner) async throws {
  let branch = try await requireBranch(git, String(localized: "Check out a branch before pushing.", bundle: .module))
  let remote = await git.probe(["config", "--get", "branch.\(branch).remote"])?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
  let merge = await git.probe(["config", "--get", "branch.\(branch).merge"])?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
  guard !remote.isEmpty, !merge.isEmpty else { throw ActionRefused(message: String(localized: "\(branch) has no upstream branch to force push to.", bundle: .module)) }
  do {
    _ = try await git.run(["push", "--force-with-lease", remote, "\(branch):\(merge)"], timeout: 0, env: noPrompt)
  } catch let error as GitError where said(error, "stale info|\\[rejected\\]") {
    throw ActionRefused(message: String(localized: "Somebody else pushed to \(remote) since your last fetch, so the force push was refused. Fetch, look at what changed, then push again.", bundle: .module))
  }
}
