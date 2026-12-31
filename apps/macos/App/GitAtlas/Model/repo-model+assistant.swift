import GitAtlasKit

// The commit box's Write button: the staged changes go to the chosen assistant after the person agreed, and the reply becomes
// the message. Only the diff and a few commit subjects leave the computer; lock files and files that may hold secrets stay out.
extension RepoModel {
  // When the Write button can be pressed, for the menu that has the same command.
  var canWriteMessage: Bool { AppDefaults.copilotEnabled && !writing && running == nil && ((status?.staged.count ?? 0) > 0 || amend) }

  func writeMessage() async {
    guard !writing else { return }
    actionFailure = nil
    let config = AppDefaults.assist
    writing = true
    defer { writing = false }
    do {
      try assistantProgram(config)
      let job = try await prepareCommitMessage(git, amend: amend, config: config)
      if AppDefaults.copilotConfirm {
        guard let answer = Prompts.ask(String(localized: "Send the staged changes to \(config.provider.noun)?"), detail: job.consent, buttons: [String(localized: "Send"), String(localized: "Send, and do not ask again")]) else { return }
        if answer == 1 { AppDefaults.store.set(false, forKey: StoreKey.copilotConfirm) }
      }
      message = try await runAssistant(prompt: job.prompt, config: config)
    } catch let block as CommitMessageBlock {
      say(block.message)
    } catch let error as AssistError {
      say(error.message)
    } catch is CancellationError {
    } catch {
      say(RepoModel.describe(error))
    }
  }
}
