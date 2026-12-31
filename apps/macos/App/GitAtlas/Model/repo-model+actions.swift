import GitAtlasKit

// Staging and committing. Each action reads the repository afterwards; the watcher would, but the screen should
// not wait for it. A refused action or a hook's report lands in `actionFailure` and nothing else changes.
extension RepoModel {
  func stage(_ paths: [String]) async {
    await perform(String(localized: "Staging")) { try await GitAtlasKit.stage(git, paths: paths) }
  }

  func unstage(_ paths: [String]) async {
    await perform(String(localized: "Unstaging")) { try await GitAtlasKit.unstage(git, paths: paths) }
  }

  // Asks first, naming the files: a discard cannot be undone.
  func discard(_ targets: [DiscardTarget]) async {
    guard !targets.isEmpty, Prompts.confirm(Confirm.discard(targets)) else { return }
    await perform(String(localized: "Discarding")) { try await GitAtlasKit.discard(git, targets: targets) }
  }

  func commit() async {
    let text = message
    let amending = amend
    let label = amending ? String(localized: "Amending") : String(localized: "Committing")
    // Looked through again here: the index may have changed since the warning was drawn.
    running = label
    let secrets = await unseenSecrets(amend: amending)
    running = nil
    if !secrets.isEmpty, !Prompts.confirm(Confirm.commitSecrets(secrets)) { return }
    let done = await perform(label) { try await GitAtlasKit.commit(git, message: text, amend: amending) }
    if done {
      message = ""
      amend = false
    }
  }

  // Ticking Amend shows the message that stays, so an empty box does not look like "no message".
  func setAmend(_ on: Bool) async {
    amend = on
    checkStagedSecrets()
    guard on, message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, let head = status?.headHash,
      let view = try? await readCommit(git, hash: head) else { return }
    message = view.detail.body.isEmpty ? view.detail.subject : "\(view.detail.subject)\n\n\(view.detail.body)"
  }

  func continueOperation() async {
    guard let kind = status?.operation else { return }
    await perform(String(localized: "Continuing")) { try await GitAtlasKit.continueOperation(git, kind: kind) }
  }

  func abortOperation() async {
    guard let kind = status?.operation else { return }
    await perform(String(localized: "Aborting")) { try await GitAtlasKit.abortOperation(git, kind: kind) }
  }

  func fetch() async {
    await perform(String(localized: "Fetching")) { try await fetchAll(git) }
  }

  @discardableResult
  func perform(_ label: String, _ work: () async throws -> Void) async -> Bool {
    running = label
    actionFailure = nil
    defer { running = nil }
    var succeeded = false
    do {
      try await work()
      succeeded = true
    } catch let error as ActionRefused {
      actionFailure = ActionFailure(message: error.message, output: nil)
    } catch let error as GitError {
      actionFailure = ActionFailure(message: error.message, output: error.output.contains("\n") ? error.output : nil)
    } catch {
      actionFailure = ActionFailure(message: "\(error)", output: nil)
    }
    await reload()
    return succeeded
  }
}
