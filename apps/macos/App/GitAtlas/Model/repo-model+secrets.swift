import GitAtlasKit

struct SecretsDialog {
  var read = 0
  var total = 0
  // Nil while the history is read.
  var found: [SecretFinding]?
  var dismissed: Set<String> = []
  var failure: String?

  var shown: [SecretFinding] { found?.filter { !dismissed.contains($0.id) } ?? [] }
}

// Warnings about what is about to be committed, and the search of the history. A dismissal is kept for this repository and holds no
// part of the value.
extension RepoModel {
  private var dismissedSecrets: Set<String> {
    Set(AppDefaults.store.dictionary(forKey: StoreKey.dismissedSecrets)?[git.cwd] as? [String] ?? [])
  }

  private func storeDismissed(_ ids: Set<String>) {
    var all = AppDefaults.store.dictionary(forKey: StoreKey.dismissedSecrets) ?? [:]
    all[git.cwd] = ids.isEmpty ? nil : ids.sorted()
    AppDefaults.store.set(all, forKey: StoreKey.dismissedSecrets)
  }

  func unseenSecrets(amend: Bool) async -> [SecretFinding] {
    let dismissed = dismissedSecrets
    return ((try? await scanStagedSecrets(git, amend: amend)) ?? []).filter { !dismissed.contains($0.id) }
  }

  // Looks through the index again when what is about to be committed has changed. One look at a time.
  func checkStagedSecrets() {
    if checkingSecrets {
      secretsAreStale = true
      return
    }
    checkingSecrets = true
    Task {
      repeat {
        secretsAreStale = false
        let amending = amend
        let index = await git.probe(["diff", "--cached", "--raw", "--no-abbrev", "-z"]) ?? ""
        let key = "\(amending) \(status?.headHash ?? "") \(index)"
        if key == checkedIndex { continue }
        let found = index.isEmpty && !amending ? [] : await unseenSecrets(amend: amending)
        checkedIndex = key
        stagedSecrets = found
      } while secretsAreStale
      checkingSecrets = false
    }
  }

  func dismissSecret(_ finding: SecretFinding) {
    storeDismissed(dismissedSecrets.union([finding.id]))
    stagedSecrets.removeAll { $0.id == finding.id }
    secretsDialog?.dismissed = dismissedSecrets
  }

  func showDismissedSecrets() {
    storeDismissed([])
    secretsDialog?.dismissed = []
    checkedIndex = ""
    checkStagedSecrets()
  }

  func ignoreSecretFile(_ path: String) async {
    await perform(String(localized: "Ignoring")) { try await ignoreNewFile(git, path: path) }
  }

  func openSecretSearch() {
    historyScan?.cancel()
    secretsDialog = SecretsDialog(dismissed: dismissedSecrets)
    historyScan = Task {
      do {
        let found = try await scanHistorySecrets(git) { read, total in
          Task { @MainActor [weak self] in self?.searched(read, of: total) }
        }
        guard !Task.isCancelled else { return }
        secretsDialog?.found = found
      } catch {
        guard !Task.isCancelled else { return }
        secretsDialog?.failure = RepoModel.describe(error)
        secretsDialog?.found = []
      }
    }
  }

  func closeSecretSearch() {
    historyScan?.cancel()
    historyScan = nil
    secretsDialog = nil
  }

  private func searched(_ read: Int, of total: Int) {
    guard let dialog = secretsDialog else { return }
    // Reports may arrive out of order.
    secretsDialog?.read = max(dialog.read, read)
    secretsDialog?.total = total
  }
}
