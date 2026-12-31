import AppKit
import GitAtlasKit

struct RemovalDialog {
  // Why it cannot be done as things are.
  var blocker: String?
  // Nil while the history is read.
  var paths: [String]?
  var query = ""
  var chosen: [String] = []
  var plan: RemovalPlan?
  var applied: RemovalPlan?
  var pending: PendingRemoval?
  // What is running; `rewriting` marks what must not be interrupted.
  var working: String?
  var rewriting = false
  var failure: String?
  var backup = true
  var backupFile: String?
  var ignore = true
  var keptTags: [String] = []
  var pushed = false
  // Where the content still is after the old commits were deleted; nil before that.
  var leftover: [String]?

  var waiting: Bool { pending.map { !$0.isEmpty } ?? false }
  var removed: Bool { applied != nil || waiting }

  var matches: [String] {
    let wanted = query.trimmingCharacters(in: .whitespaces)
    let found = (paths ?? []).filter { !chosen.contains($0) && (wanted.isEmpty || $0.localizedCaseInsensitiveContains(wanted)) }
    return chosen + found.prefix(200)
  }
}

// Taking files out of the history: a preview that writes nothing, then the rewrite, then what the remote needs.
extension RepoModel {
  func openRemoval(path: String? = nil) {
    removalTask?.cancel()
    removalDialog = RemovalDialog(chosen: path.map { [$0] } ?? [])
    removalTask = Task {
      do {
        let pending = try await pendingRemoval(git)
        let blocker = pending.isEmpty ? try await removalBlocker(git) : nil
        removalDialog?.pending = pending
        removalDialog?.blocker = blocker
        let paths = try await historyPaths(git)
        guard !Task.isCancelled else { return }
        removalDialog?.paths = paths
      } catch {
        guard !Task.isCancelled else { return }
        removalDialog?.failure = RepoModel.describe(error)
        removalDialog?.paths = []
      }
    }
  }

  func closeRemoval() {
    guard removalDialog?.rewriting != true else { return }
    removalTask?.cancel()
    removalTask = nil
    removalDialog = nil
  }

  func toggleRemovalPath(_ path: String) {
    if let at = removalDialog?.chosen.firstIndex(of: path) { removalDialog?.chosen.remove(at: at) } else { removalDialog?.chosen.append(path) }
  }

  func previewRemoval() {
    guard let chosen = removalDialog?.chosen, !chosen.isEmpty else { return }
    removalDialog?.failure = nil
    removalDialog?.plan = nil
    removalDialog?.working = String(localized: "Reading the history")
    removalTask = Task {
      do {
        let plan = try await planRemoval(git, paths: chosen)
        guard !Task.isCancelled else { return }
        removalDialog?.plan = plan
      } catch {
        guard !Task.isCancelled else { return }
        removalDialog?.failure = RepoModel.describe(error)
      }
      removalDialog?.working = nil
    }
  }

  func leaveRemovalPreview() {
    removalDialog?.plan = nil
    removalDialog?.failure = nil
  }

  private func backupLocation() -> String? {
    #if DEBUG
    if let path = ProcessInfo.processInfo.environment["GITATLAS_BACKUP"] { return path }
    #endif
    let folder = URL(fileURLWithPath: git.cwd)
    let panel = NSSavePanel()
    panel.directoryURL = folder.deletingLastPathComponent()
    panel.nameFieldStringValue = "\(folder.lastPathComponent)-before-removal.bundle"
    panel.message = String(localized: "The backup still holds the file. Delete it once you are sure.")
    return panel.runModal() == .OK ? panel.url?.path : nil
  }

  // Runs one step that changes things, with the window kept open until it is over.
  private func rewriting(_ label: String, _ work: () async throws -> Void) async {
    removalDialog?.failure = nil
    removalDialog?.working = label
    removalDialog?.rewriting = true
    do { try await work() } catch { removalDialog?.failure = RepoModel.describe(error) }
    removalDialog?.working = nil
    removalDialog?.rewriting = false
    await reload()
  }

  func applyRemovalPlan() async {
    guard let dialog = removalDialog, let plan = dialog.plan, Prompts.confirm(Confirm.removeFromHistory(plan)) else { return }
    var backup: String?
    if dialog.backup {
      guard let file = backupLocation() else { return }
      backup = file
    }
    await rewriting(String(localized: "Rewriting the history")) {
      try await applyRemoval(git, plan, backup: backup)
      removalDialog?.applied = plan
      removalDialog?.backupFile = backup
      removalDialog?.pending = try await pendingRemoval(git)
      // So the file that stayed in the folder is not committed again by the next "Stage all".
      if dialog.ignore {
        for path in plan.paths where FileManager.default.fileExists(atPath: "\(git.cwd)/\(path)") { try await ignoreNewFile(git, path: path) }
      }
    }
  }

  func pushRemovalHistory() async {
    guard let pending = removalDialog?.pending, Prompts.confirm(Confirm.forcePushRemoval(pending)) else { return }
    await rewriting(String(localized: "Pushing")) {
      removalDialog?.keptTags = try await pushRemoval(git)
      removalDialog?.pending = try await pendingRemoval(git)
      removalDialog?.pushed = true
    }
  }

  func giveUpRemovalHistoryPush() async {
    guard Prompts.confirm(Confirm.giveUpRemovalPush()) else { return }
    await rewriting(String(localized: "Giving up")) {
      try await discardPendingRemoval(git)
      removalDialog?.pending = nil
    }
    // With nothing done in this window yet, there is nothing left to show.
    if removalDialog?.applied == nil { closeRemoval() }
  }

  func purgeRemovedCommits() async {
    guard Prompts.confirm(Confirm.purgeRemoved()) else { return }
    let plan = removalDialog?.applied
    await rewriting(String(localized: "Deleting the old commits")) {
      removalDialog?.leftover = try await purgeRemoved(git, plan)
    }
  }
}
