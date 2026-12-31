import Foundation

// Untracked files are stashed too, as the extension does.
public func createStash(_ git: GitRunner, message: String = "") async throws {
  let text = message.trimmingCharacters(in: .whitespacesAndNewlines)
  let output = try await git.run(["stash", "push", "--include-untracked"] + (text.isEmpty ? [] : ["-m", text]))
  if output.range(of: "No local changes", options: .caseInsensitive) != nil { throw ActionRefused(message: String(localized: "There are no changes to stash.", bundle: .module)) }
}

public func applyStash(_ git: GitRunner, ref: String) async throws {
  try await guardConflicts(String(localized: "Applying the stash stopped on conflicts.", bundle: .module)) { _ = try await git.run(["stash", "apply", ref]) }
}

public func popStash(_ git: GitRunner, ref: String) async throws {
  try await guardConflicts(String(localized: "Applying the stash stopped on conflicts.", bundle: .module)) { _ = try await git.run(["stash", "pop", ref]) }
}

public func dropStash(_ git: GitRunner, ref: String) async throws { _ = try await git.run(["stash", "drop", ref]) }
