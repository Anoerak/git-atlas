import GitAtlasKit

struct ReflogDialog {
  var data: ReflogData?
}

struct HealthDialog {
  var data: HealthData?
  var view = HealthView()
  var selected: Set<String> = []
  // The ref the person chose to compare with; nil lets Git Atlas find the main branch.
  var wantedBase: String?
  var failure: String?
}

// The two lists of the Tools menu: where HEAD has been, and which branches can go.
extension RepoModel {
  func openReflog() async {
    reflogDialog = ReflogDialog()
    let data = await readReflog(git)
    if reflogDialog != nil { reflogDialog?.data = data }
  }

  // The dialog closes first: the question is asked on its own, and the graph refreshes behind it.
  func undoFromDialog() async {
    reflogDialog = nil
    await undo()
  }

  func restoreFromDialog(_ hash: String) async {
    reflogDialog = nil
    await restore(hash)
  }

  func branchFromDialog(_ hash: String) async {
    reflogDialog = nil
    await createBranch(from: hash)
  }

  func restore(_ hash: String) async {
    do {
      let plan = try await planRestore(git, hash: hash)
      guard Prompts.confirm(Confirm.restore(plan)) else { return }
      await perform(String(localized: "Restoring")) { try await GitAtlasKit.restore(git, hash: hash) }
    } catch let error as ActionRefused {
      say(error.message)
    } catch {
      say(RepoModel.describe(error))
    }
  }

  func openHealth() async {
    healthDialog = HealthDialog()
    await loadHealth()
  }

  func loadHealth() async {
    guard let wanted = healthDialog else { return }
    do {
      let data = try await readHealth(git, wantedBase: wanted.wantedBase)
      guard healthDialog != nil else { return }
      healthDialog?.data = data
      healthDialog?.failure = nil
      // A branch that vanished (deleted elsewhere) cannot stay ticked.
      let known = Set(data.branches.map(\.fullName))
      healthDialog?.selected.formIntersection(known)
    } catch {
      healthDialog?.failure = RepoModel.describe(error)
    }
  }

  func chooseHealthBase(_ ref: String?) async {
    healthDialog?.wantedBase = ref
    healthDialog?.data = nil
    await loadHealth()
  }

  func deleteTicked() async {
    guard let dialog = healthDialog, let data = dialog.data else { return }
    let items = tickedBranches(data.branches, dialog.view, selected: dialog.selected).map(DeleteItem.init)
    if let blocked = await deletionBlocked(git, items, base: data.base) { return say(blocked) }
    guard Prompts.confirm(deleteConfirmation(items, base: data.base)) else { return }
    var result: BulkDeletion?
    await perform(String(localized: "Deleting branches")) { result = await deleteBranches(git, items) }
    if let result { say(result.message) }
    healthDialog?.selected = []
    await loadHealth()
  }
}
