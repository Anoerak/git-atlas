import Foundation

// Why no message can be written for what is staged, in words for the person.
public struct CommitMessageBlock: Error, Sendable, Equatable {
  public var message: String
}

// What goes to the assistant: the prompt, and the text that tells the person what is in it before it is sent.
public struct CommitMessageJob: Sendable, Equatable {
  public var prompt: String
  public var consent: String
}

private func plural(_ count: Int, _ word: String) -> String { "\(count) \(word)\(count == 1 ? "" : "s")" }

func consentText(_ changes: StagedChanges, chars: Int, shown: Int, to recipient: String) -> String {
  var lines = [
    "Git Atlas sends these to \(recipient) to write the message:",
    "- the changes of \(plural(shown, "staged file")) (about \(max(1, Int((Double(chars) / 1024).rounded()))) KB)",
    "- the subjects of your last \(plural(changes.recent.count, "commit"))",
  ]
  if !changes.leftOut.isEmpty { lines += ["", "\(plural(changes.leftOut.count, "file")) left out: \(leftOutText(changes.leftOut.map(\.reason)))."] }
  lines += ["", "Nothing else leaves your computer."]
  return lines.joined(separator: "\n")
}

// Reads the staged changes (or the amended commit) and builds what is sent. Lock files and files that may hold secrets stay out.
public func prepareCommitMessage(_ git: GitRunner, amend: Bool, config: AssistConfig = AssistConfig()) async throws -> CommitMessageJob {
  let changes = try await readStagedChanges(git, amend: amend)
  if changes.files.isEmpty { throw CommitMessageBlock(message: amend ? "This commit has no changes to describe." : "Nothing is staged. Stage some changes first.") }
  if changes.patches.isEmpty {
    throw CommitMessageBlock(message: "Git Atlas does not send \(leftOutText(changes.leftOut.map(\.reason))), and that is all that is staged. Write this message yourself.")
  }
  let patches = fitPatches(changes.patches)
  let files = changes.included.map { "\($0.status.rawValue) \($0.path)" } + changes.leftOut.map { "\($0.file.status.rawValue) \($0.file.path) (changes not shown)" }
  let prompt = buildCommitPrompt(PromptInput(branch: changes.branch, recent: changes.recent, files: files, patches: patches, amending: changes.amending))
  return CommitMessageJob(prompt: prompt, consent: consentText(changes, chars: patches.text.utf16.count, shown: patches.shown, to: config.recipient))
}
