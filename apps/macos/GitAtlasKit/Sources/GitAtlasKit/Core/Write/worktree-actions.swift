import Foundation

// An action that did not run for a reason the person can fix: no message, nothing staged.
public struct ActionRefused: Error, Sendable {
  public let message: String
}

public func stage(_ git: GitRunner, paths: [String]) async throws {
  _ = try await git.run(["add", "--"] + paths)
}

public func unstage(_ git: GitRunner, paths: [String]) async throws {
  _ = try await git.run(["reset", "-q", "--"] + paths)
}

public func unstageAll(_ git: GitRunner) async throws {
  _ = try await git.run(["reset", "-q"])
}

// With `amend` and an empty message the old message stays. No timeout: a hook may run for as long as it likes.
public func commit(_ git: GitRunner, message: String, amend: Bool) async throws {
  let text = message.trimmingCharacters(in: .whitespacesAndNewlines)
  if text.isEmpty && !amend { throw ActionRefused(message: String(localized: "Enter a commit message.", bundle: .module)) }
  let hasStaged = await git.probe(["diff", "--cached", "--quiet"]) == nil
  if !hasStaged && !amend { throw ActionRefused(message: String(localized: "Nothing is staged. Stage some changes first.", bundle: .module)) }
  let args = ["commit"] + (amend ? ["--amend"] : []) + (text.isEmpty ? ["--no-edit"] : ["-F", "-"])
  _ = try await git.run(args, stdin: text, timeout: 0)
}
