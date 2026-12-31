import Foundation

private func word(_ kind: OperationKind) -> String { kind.rawValue }

// Continue a stopped operation. Git is run with the editor turned off, so a rebase or merge keeps its message and never waits for one.
// Refused while a file is still unmerged: continuing then only makes git complain.
public func continueOperation(_ git: GitRunner, kind: OperationKind) async throws {
  let unmerged = try await git.run(["diff", "--name-only", "--diff-filter=U"]).trimmingCharacters(in: .whitespacesAndNewlines)
  if !unmerged.isEmpty { throw ActionRefused(message: String(localized: "Resolve the files in conflict first.", bundle: .module)) }
  _ = try await git.run([word(kind), "--continue"], timeout: 0, env: ["GIT_EDITOR": "true", "GIT_SEQUENCE_EDITOR": "true"])
}

// Abort restores the repository to how it was before the operation. Whatever was resolved by hand during it is thrown away.
public func abortOperation(_ git: GitRunner, kind: OperationKind) async throws {
  _ = try await git.run([word(kind), "--abort"], timeout: 0)
}

// What the confirmation says under the question "Abort the <operation>?", so the window and the notch ask the same thing.
public func abortWarning(kind: OperationKind) -> String {
  switch kind {
  case .rebase: String(localized: "The branch goes back to how it was before the rebase started, and what you resolved so far is thrown away.", bundle: .module)
  case .merge: String(localized: "The files go back to how they were before the merge, and what you resolved so far is thrown away.", bundle: .module)
  case .cherryPick: String(localized: "Nothing from the cherry-pick is kept, and what you resolved so far is thrown away.", bundle: .module)
  case .revert: String(localized: "Nothing from the revert is kept, and what you resolved so far is thrown away.", bundle: .module)
  }
}
