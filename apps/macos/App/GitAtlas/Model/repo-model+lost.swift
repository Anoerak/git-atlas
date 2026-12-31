import GitAtlasKit

struct LostDialog {
  // Nil while the reflogs are read.
  var tips: [LostTip]?
  var searchedAll = false
  var searching = false
  var open: Set<String> = []
  var details: [String: LostDetail] = [:]
  var keeping: Set<String> = []
  // The branches made here, by the commit they keep.
  var kept: [String: String] = [:]
  var status: String?
  var failed = false
}

// Lost and Found, the third list of the Tools menu.
extension RepoModel {
  func openLost() async {
    lostSearch?.cancel()
    lostDialog = LostDialog()
    do {
      let tips = try await readLost(git)
      lostDialog?.tips = tips
    } catch {
      lostDialog?.tips = []
      sayLost(RepoModel.describe(error), failed: true)
    }
  }

  func searchLostDeeper() {
    guard lostDialog?.searching == false else { return }
    lostDialog?.searching = true
    lostDialog?.status = nil
    lostSearch = Task {
      do {
        let tips = try await readLostDeep(git)
        guard !Task.isCancelled else { return }
        lostDialog?.tips = tips
        lostDialog?.searchedAll = true
      } catch {
        guard !Task.isCancelled else { return }
        sayLost(RepoModel.describe(error), failed: true)
      }
      lostDialog?.searching = false
    }
  }

  func toggleLost(_ hash: String) async {
    guard lostDialog != nil else { return }
    if lostDialog?.open.remove(hash) != nil { return }
    lostDialog?.open.insert(hash)
    guard lostDialog?.details[hash] == nil else { return }
    do {
      let detail = try await readLostDetail(git, hash: hash)
      lostDialog?.details[hash] = detail
    } catch {
      sayLost(RepoModel.describe(error), failed: true)
    }
  }

  func keepFromDialog(_ commit: LostCommit) async {
    // A second click while the first runs would make a second branch.
    guard let dialog = lostDialog, dialog.kept[commit.hash] == nil, !dialog.keeping.contains(commit.hash) else { return }
    lostDialog?.keeping.insert(commit.hash)
    do {
      let name = try await keepLost(git, hash: commit.hash, subject: commit.subject)
      lostDialog?.kept[commit.hash] = name
      sayLost(String(localized: "Kept as \(name). It is under Branches in the sidebar."), failed: false)
      await reload()
    } catch {
      sayLost(RepoModel.describe(error), failed: true)
    }
    lostDialog?.keeping.remove(commit.hash)
  }

  func closeLost() {
    lostSearch?.cancel()
    lostSearch = nil
    lostDialog = nil
  }

  private func sayLost(_ text: String, failed: Bool) {
    lostDialog?.status = text
    lostDialog?.failed = failed
  }
}
