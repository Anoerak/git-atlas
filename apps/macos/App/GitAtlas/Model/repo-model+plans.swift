import GitAtlasKit

struct MoveDialog {
  var branch: String
  var hash: String
  var plan: MovePlan?
  var error: String?
}

struct PickDialog {
  var hash: String
  var target: String
  var plan: PickPlan?
  var error: String?
  var checkout = false
  var record = true
}

struct MergeDialog {
  var target: String
  var into: String
  var preview: MergePreview?
  var error: String?
  var mode: MergeMode = .fastForward
}

// The three questions that show what they would do before they do it: move a branch, cherry-pick onto another branch, merge.
// Each reads its plan on a copy, so nothing in the repository changes until the person confirms.
extension RepoModel {
  func openMove(branch: String, hash: String) async {
    planSequence += 1
    let sequence = planSequence
    moveDialog = MoveDialog(branch: branch, hash: hash)
    do {
      let plan = try await readMovePlan(git, branch: branch, to: hash)
      if sequence == planSequence { moveDialog?.plan = plan }
    } catch {
      if sequence == planSequence { moveDialog?.error = RepoModel.describe(error) }
    }
  }

  func closeMove() {
    planSequence += 1
    moveDialog = nil
  }

  func confirmMove() async {
    guard let dialog = moveDialog else { return }
    closeMove()
    await perform(String(localized: "Moving \(dialog.branch)")) { _ = try await moveBranch(git, branch: dialog.branch, hash: dialog.hash) }
  }

  func openPick(hash: String, target: String) async {
    planSequence += 1
    let sequence = planSequence
    pickDialog = PickDialog(hash: hash, target: target)
    do {
      let plan = try await readPickPlan(git, hash: hash, target: target)
      if sequence == planSequence { pickDialog?.plan = plan }
    } catch {
      if sequence == planSequence { pickDialog?.error = RepoModel.describe(error) }
    }
  }

  func closePick() {
    planSequence += 1
    pickDialog = nil
  }

  func confirmPick() async {
    guard let dialog = pickDialog else { return }
    closePick()
    var said = ""
    let done = await perform(String(localized: "Cherry-picking")) {
      said = try await pickOnto(git, hash: dialog.hash, target: dialog.target, record: dialog.record, checkout: dialog.checkout)
    }
    if done, said.contains(pickCheckoutFailed) { say(said) }
  }

  // A conflict is resolved on the branch itself: check it out, then the ordinary cherry-pick takes over.
  func checkoutPickTarget() async {
    guard let dialog = pickDialog else { return }
    closePick()
    await checkout(dialog.target, kind: .branch)
  }

  func openMerge(_ ref: String) async {
    guard let into = await currentBranch(git) else { return say(String(localized: "Check out a branch before merging.")) }
    planSequence += 1
    let sequence = planSequence
    mergeDialog = MergeDialog(target: ref, into: into)
    do {
      let preview = try await readMergePreview(git, base: "HEAD", target: ref)
      if sequence == planSequence { mergeDialog?.preview = preview }
    } catch {
      if sequence == planSequence { mergeDialog?.error = RepoModel.describe(error) }
    }
  }

  func closeMerge() {
    planSequence += 1
    mergeDialog = nil
  }

  func confirmMerge() async {
    guard let dialog = mergeDialog else { return }
    closeMerge()
    await perform(String(localized: "Merging")) { try await GitAtlasKit.merge(git, ref: dialog.target, mode: dialog.mode) }
  }
}
