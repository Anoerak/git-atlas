import Foundation

public enum CheckoutKind: Sendable { case branch, remote, tag, commit }

// "origin/main" is the remote "origin" and the branch "main"; the longest remote name wins, as a remote's own name may contain a slash.
private func splitRemoteRef(_ git: GitRunner, _ ref: String) async -> (remote: String, branch: String)? {
  let remotes = await listRemotes(git).sorted { $0.count > $1.count }
  guard let remote = remotes.first(where: { ref.hasPrefix("\($0)/") }) else { return nil }
  return (remote, String(ref.dropFirst(remote.count + 1)))
}

public func checkout(_ git: GitRunner, ref: String, kind: CheckoutKind) async throws {
  switch kind {
  case .remote:
    guard let parts = await splitRemoteRef(git, ref) else { throw ActionRefused(message: String(localized: "\(ref) is not a remote branch.", bundle: .module)) }
    let exists = await git.probe(["rev-parse", "--verify", "-q", "refs/heads/\(parts.branch)"]) != nil
    // The local name is given, because `checkout --track origin/x` takes everything after the first slash as the name, which is wrong
    // for a remote called "team/origin".
    _ = try await git.run(exists ? ["checkout", parts.branch, "--"] : ["checkout", "-b", parts.branch, "--track", ref, "--"])
  case .branch: _ = try await git.run(["checkout", ref, "--"])
  case .tag, .commit: _ = try await git.run(["checkout", "--detach", ref, "--"])
  }
}

// What is wrong with a name for a new or renamed branch; nil when it is fine.
public func branchNameError(_ git: GitRunner, _ name: String) async -> String? {
  if name.trimmingCharacters(in: .whitespaces).isEmpty { return String(localized: "Enter a name.", bundle: .module) }
  return await git.probe(["check-ref-format", "--branch", name]) == nil ? String(localized: "\"\(name)\" is not a valid branch name.", bundle: .module) : nil
}

public func createBranch(_ git: GitRunner, name: String, from: String) async throws {
  _ = try await git.run(["checkout", "-b", name.trimmingCharacters(in: .whitespaces), from, "--"])
}

public func renameBranch(_ git: GitRunner, from current: String, to name: String) async throws {
  _ = try await git.run(["branch", "-m", current, name.trimmingCharacters(in: .whitespaces)])
}

public enum BranchDeletion: Sendable { case deleted, notFullyMerged }

// -d refuses a branch whose commits are not merged anywhere else; the caller asks and comes back with force.
public func deleteBranch(_ git: GitRunner, name: String, force: Bool = false) async throws -> BranchDeletion {
  do {
    _ = try await git.run(["branch", force ? "-D" : "-d", name])
    return .deleted
  } catch let error as GitError where !force && error.stderr.range(of: "not fully merged", options: .caseInsensitive) != nil {
    return .notFullyMerged
  }
}

public func deleteRemoteBranch(_ git: GitRunner, remote: String, name: String) async throws {
  let branch = name.hasPrefix("\(remote)/") ? String(name.dropFirst(remote.count + 1)) : name
  _ = try await git.run(["push", remote, ":refs/heads/\(branch)"], timeout: 0)
}

public func tagNameError(_ git: GitRunner, _ name: String) async -> String? {
  if name.trimmingCharacters(in: .whitespaces).isEmpty { return String(localized: "Enter a name.", bundle: .module) }
  return await git.probe(["check-ref-format", "refs/tags/\(name)"]) == nil ? String(localized: "\"\(name)\" is not a valid tag name.", bundle: .module) : nil
}

// A lightweight tag is just a name; with a message it is annotated and keeps the author and the date.
public func createTag(_ git: GitRunner, name: String, at: String, message: String? = nil) async throws {
  let clean = name.trimmingCharacters(in: .whitespaces)
  if let message { _ = try await git.run(["tag", "-a", clean, "-m", message, at]) } else { _ = try await git.run(["tag", clean, at]) }
}

public func deleteTag(_ git: GitRunner, name: String) async throws { _ = try await git.run(["tag", "-d", name]) }

public func pushTag(_ git: GitRunner, remote: String, name: String) async throws {
  _ = try await git.run(["push", remote, "refs/tags/\(name)"], timeout: 0)
}
