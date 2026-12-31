import Foundation

extension GitError {
  // Merge, rebase, cherry-pick, revert and stash report conflicts on stdout with a non-zero exit.
  public var isConflict: Bool {
    "\(stdout)\n\(stderr)".range(of: "CONFLICT|Automatic merge failed|could not apply|conflicts? ", options: [.regularExpression, .caseInsensitive]) != nil
  }
}

// Runs a step that can stop on conflicts and says so, instead of showing git's own text.
func guardConflicts(_ stopped: String, _ step: () async throws -> Void) async throws {
  do { try await step() } catch let error as GitError where error.isConflict {
    throw ActionRefused(message: "\(stopped) \(String(localized: "Resolve them in the Changes tab, then continue or abort.", bundle: .module))")
  }
}

// git refuses a reset --keep or a checkout that would overwrite local changes; say what to do about it.
func explainLocalChanges(_ step: () async throws -> Void) async throws {
  do { try await step() } catch let error as GitError where "\(error.stderr)".range(of: "not uptodate|would be overwritten|Cannot merge", options: [.regularExpression, .caseInsensitive]) != nil {
    throw ActionRefused(message: String(localized: "\(error.message) Commit or stash your local changes, then try again.", bundle: .module))
  }
}

public func currentBranch(_ git: GitRunner) async -> String? {
  let name = await git.probe(["symbolic-ref", "--short", "-q", "HEAD"])?.trimmingCharacters(in: .whitespacesAndNewlines)
  return name?.isEmpty == false ? name : nil
}

func requireBranch(_ git: GitRunner, _ refusal: String) async throws -> String {
  guard let branch = await currentBranch(git) else { throw ActionRefused(message: refusal) }
  return branch
}

// A stopped merge, rebase, cherry-pick or revert has to be finished or aborted before anything moves the branch again.
public func guardNoOperation(_ git: GitRunner) async throws {
  if let operation = await readOperation(git) { throw ActionRefused(message: String(localized: "A \(operation.localizedName) is in progress. Finish or abort it first.", bundle: .module)) }
}

public func listRemotes(_ git: GitRunner) async -> [String] {
  (await git.probe(["remote"]) ?? "").components(separatedBy: "\n").map { $0.trimmingCharacters(in: .whitespaces) }.filter { !$0.isEmpty }
}
