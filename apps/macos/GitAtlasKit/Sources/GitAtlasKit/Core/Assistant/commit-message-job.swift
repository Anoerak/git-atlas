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


func consentText(_ changes: StagedChanges, chars: Int, shown: Int, to recipient: String) -> String {
  var lines = [
    String(localized: "Git Atlas sends these to \(recipient) to write the message:", bundle: .module),
    "- " + String(localized: "the changes of \(String(localized: "\(shown) staged files", bundle: .module)) (about \(max(1, Int((Double(chars) / 1024).rounded()))) KB)", bundle: .module),
    "- " + String(localized: "the subjects of your last \(changes.recent.count) commits", bundle: .module),
  ]
  if !changes.leftOut.isEmpty { lines += ["", String(localized: "\(filesText(changes.leftOut.count)) left out: \(leftOutText(changes.leftOut.map(\.reason))).", bundle: .module)] }
  lines += ["", String(localized: "Nothing else leaves your computer.", bundle: .module)]
  return lines.joined(separator: "\n")
}

// Reads the staged changes (or the amended commit) and builds what is sent. Lock files and files that may hold secrets stay out.
public func prepareCommitMessage(_ git: GitRunner, amend: Bool, config: AssistConfig = AssistConfig()) async throws -> CommitMessageJob {
  let changes = try await readStagedChanges(git, amend: amend)
  if changes.files.isEmpty { throw CommitMessageBlock(message: amend ? String(localized: "This commit has no changes to describe.", bundle: .module) : String(localized: "Nothing is staged. Stage some changes first.", bundle: .module)) }
  if changes.patches.isEmpty {
    throw CommitMessageBlock(message: String(localized: "Git Atlas does not send \(leftOutText(changes.leftOut.map(\.reason))), and that is all that is staged. Write this message yourself.", bundle: .module))
  }
  let patches = fitPatches(changes.patches)
  let files = changes.included.map { "\($0.status.rawValue) \($0.path)" } + changes.leftOut.map { "\($0.file.status.rawValue) \($0.file.path) (changes not shown)" }
  let prompt = buildCommitPrompt(PromptInput(branch: changes.branch, recent: changes.recent, files: files, patches: patches, amending: changes.amending))
  return CommitMessageJob(prompt: prompt, consent: consentText(changes, chars: patches.text.utf16.count, shown: patches.shown, to: config.recipient))
}
