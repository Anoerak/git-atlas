import Foundation

public struct RebaseRun: Sendable {
  // The commit to rebase onto, and how the user named it.
  public var onto: String
  public var label: String
  // The tip the plan was made for.
  public var head: String
  public var steps: [PlanStep]
  public var options: RebaseOptions
  public init(onto: String, label: String, head: String, steps: [PlanStep], options: RebaseOptions) {
    self.onto = onto
    self.label = label
    self.head = head
    self.steps = steps
    self.options = options
  }
}

public struct RebaseOutcome: Equatable, Sendable {
  public var message: String
  // The rebase waits for the person: a conflict, an edit stop or a failed command.
  public var stopped: Bool
}

private let folderName = "git-atlas-rebase"

// Inside the git directory, so nothing shows up in the work tree and it goes with the repository.
func rebaseFolder(_ git: GitRunner) async throws -> String {
  let gitDir = try await git.run(["rev-parse", "--absolute-git-dir"]).trimmingCharacters(in: .whitespacesAndNewlines)
  return "\(gitDir)/\(folderName)"
}

func removeRebaseFiles(_ git: GitRunner) async {
  if let dir = try? await rebaseFolder(git) { try? FileManager.default.removeItem(atPath: dir) }
}

// The todo and the messages it reads, fresh for this rebase. The rebase can stop and be continued much later, so they stay until it ends.
private func writeRebaseFiles(_ todo: Todo, dir: String) throws -> String {
  let manager = FileManager.default
  try? manager.removeItem(atPath: dir)
  try manager.createDirectory(atPath: dir, withIntermediateDirectories: true)
  let path = "\(dir)/todo"
  try todo.text.write(toFile: path, atomically: true, encoding: .utf8)
  for file in todo.files { try file.text.write(toFile: "\(dir)/\(file.name)", atomically: true, encoding: .utf8) }
  return path
}

private func badPlan(_ run: RebaseRun) -> String? {
  let full = #"^[0-9a-f]{40}([0-9a-f]{24})?$"#
  func isHash(_ text: String) -> Bool { text.range(of: full, options: .regularExpression) != nil }
  if !isHash(run.onto) || !isHash(run.head) { return String(localized: "The rebase base is not a commit.", bundle: .module) }
  if run.steps.isEmpty { return String(localized: "There is nothing to rebase.", bundle: .module) }
  if run.steps.contains(where: { !isHash($0.hash) }) { return String(localized: "The plan holds a line git would not understand.", bundle: .module) }
  return nil
}


// What to tell after a rebase that ended: the branch is rewritten, so the upstream may now be behind it in git's eyes.
private func afterwards(_ git: GitRunner, label: String, kept: Int) async -> String {
  var notes = [String(localized: "Rebased \(commitsText(kept)) onto \(label).", bundle: .module)]
  if let behind = Int((await git.probe(["rev-list", "--count", "HEAD..@{u}"]) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)), behind > 0 {
    notes.append(String(localized: "Commits that were already on the upstream branch changed, so the branch needs a force push.", bundle: .module))
  }
  if let status = try? await readParsedStatus(git), !status.conflicted.isEmpty { notes.append(String(localized: "Your stashed changes conflict with the result. They are still in the stash.", bundle: .module)) }
  return notes.joined(separator: " ")
}

// Runs `git rebase -i` with the plan as its todo, so hooks, conflicts and stops behave as in a terminal.
public func runRebase(_ git: GitRunner, _ run: RebaseRun) async throws -> RebaseOutcome {
  if let invalid = badPlan(run) { throw ActionRefused(message: invalid) }
  if let operation = await readOperation(git) { throw ActionRefused(message: String(localized: "A \(operation.localizedName) is in progress. Finish or abort it first.", bundle: .module)) }
  let branch = try await requireBranch(git, String(localized: "Check out a branch before rebasing it.", bundle: .module))
  if try await git.run(["rev-parse", "HEAD"]).trimmingCharacters(in: .whitespacesAndNewlines) != run.head {
    throw ActionRefused(message: String(localized: "\(branch) changed since the editor opened. Close it and open it again.", bundle: .module))
  }

  let dir = try await rebaseFolder(git)
  let todo = buildTodo(run.steps, dir: dir, git: git.binary)
  let todoPath = try writeRebaseFiles(todo, dir: dir)
  var backup: String?
  if run.options.backup {
    let name = await freeBackupName(git, branch: branch)
    _ = try await git.run(["branch", name, "HEAD"])
    backup = name
  }

  let kept = run.steps.filter { $0.action != .drop && !melts($0.action) }.count
  do {
    _ = try await git.run(
      ["rebase", "-i", run.options.autostash ? "--autostash" : "--no-autostash", "--no-autosquash", run.onto], timeout: 0,
      env: ["GIT_SEQUENCE_EDITOR": "cp \(shellQuote(todoPath))"])
  } catch let error as GitError {
    guard await readOperation(git) == .rebase else {
      await removeRebaseFiles(git)
      throw error
    }
    if error.isConflict { return RebaseOutcome(message: String(localized: "Rebase stopped on conflicts. Resolve them in the Changes tab, then continue or abort.", bundle: .module), stopped: true) }
    return RebaseOutcome(message: String(localized: "The rebase stopped: \(error.message) Fix it in the Changes tab, then continue or abort.", bundle: .module), stopped: true)
  }
  if await readOperation(git) == .rebase {
    return RebaseOutcome(message: String(localized: "The rebase stopped to let you edit a commit. Amend it, then continue from the Changes tab.", bundle: .module), stopped: true)
  }
  await removeRebaseFiles(git)
  let backupNote = backup.map { String(localized: " The old branch is kept as \($0).", bundle: .module) } ?? ""
  return RebaseOutcome(message: "\(await afterwards(git, label: run.label, kept: kept))\(backupNote)", stopped: false)
}
