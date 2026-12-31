import GitAtlasKit

// The commit box's Write button: the staged changes go to Copilot through its command line tool after the person agreed, and the reply
// becomes the message. Only the diff and a few commit subjects leave the computer; lock files and files that may hold secrets stay out.
extension RepoModel {
  // When the Write button can be pressed, for the menu that has the same command.
  var canWriteMessage: Bool { AppDefaults.copilotEnabled && !writing && running == nil && ((status?.staged.count ?? 0) > 0 || amend) }

  func writeMessage() async {
    guard !writing else { return }
    actionFailure = nil
    guard let executable = findCopilot(custom: AppDefaults.copilotPath) else {
      say(CopilotError.notInstalled.message)
      return
    }
    writing = true
    defer { writing = false }
    do {
      let job = try await prepareCommitMessage(git, amend: amend)
      if AppDefaults.copilotConfirm {
        guard let answer = Prompts.ask("Send the staged changes to Copilot?", detail: job.consent, buttons: ["Send", "Send, and do not ask again"]) else { return }
        if answer == 1 { AppDefaults.store.set(false, forKey: StoreKey.copilotConfirm) }
      }
      message = try await runCopilot(prompt: job.prompt, model: AppDefaults.copilotModel, executable: executable)
    } catch let block as CommitMessageBlock {
      say(block.message)
    } catch let error as CopilotError {
      say(error.message)
    } catch is CancellationError {
    } catch {
      say(RepoModel.describe(error))
    }
  }
}
