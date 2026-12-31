import GitAtlasKit
import SwiftUI

struct RebaseDialog {
  var onto: String
  var source: RebaseSource?
  var plan: RebasePlan?
  var initial: RebasePlan?
  var index: CommitIndex = [:]
  var check: RebaseCheck?
  var checking = false
  var options = RebaseOptions(autostash: true, backup: true)
  var failure: String?

  var edited: Bool { plan != initial }
  var problem: String? { plan.flatMap { $0.problem(index) } }
}

// The interactive rebase editor: the plan lives here while the sheet is open, and git is only touched when it starts.
extension RepoModel {
  func openRebase(onto: String) async {
    guard await currentBranch(git) != nil else { return say(String(localized: "Check out a branch before rebasing.")) }
    rebaseDialog = RebaseDialog(onto: onto)
    do {
      let source = try await readRebaseSource(git, onto: onto)
      guard rebaseDialog != nil else { return }
      if let error = source.error {
        rebaseDialog = nil
        return say(error)
      }
      let plan = RebasePlan(commits: source.commits, autoSquash: source.autoSquash)
      rebaseDialog?.source = source
      rebaseDialog?.plan = plan
      rebaseDialog?.initial = plan
      rebaseDialog?.index = indexCommits(source.commits)
      rebaseDialog?.options = RebaseOptions(autostash: source.autostash, backup: source.backup)
      scheduleRebaseCheck()
    } catch {
      rebaseDialog = nil
      say(RepoModel.describe(error))
    }
  }

  func closeRebase() {
    rebaseCheckTask?.cancel()
    rebaseDialog = nil
  }

  func editRebase(_ change: (RebasePlan) -> RebasePlan) {
    guard let plan = rebaseDialog?.plan else { return }
    let next = change(plan)
    if next == plan { return }
    rebaseDialog?.plan = next
    rebaseDialog?.failure = nil
    scheduleRebaseCheck()
  }

  // Tries the plan on a copy after a short pause, so dragging a row does not run git for every step of the drag.
  func scheduleRebaseCheck() {
    rebaseCheckTask?.cancel()
    guard let dialog = rebaseDialog, let plan = dialog.plan, let source = dialog.source else { return }
    rebaseDialog?.checking = true
    let steps = plan.steps(dialog.index)
    let onto = source.base.hash
    rebaseCheckTask = Task {
      try? await Task.sleep(for: .milliseconds(250))
      if Task.isCancelled { return }
      let check = try? await checkRebase(git, onto: onto, steps: steps)
      if Task.isCancelled { return }
      rebaseDialog?.check = check
      rebaseDialog?.checking = false
    }
  }

  func startRebase() async {
    guard let dialog = rebaseDialog, let source = dialog.source, let plan = dialog.plan else { return }
    if let problem = dialog.problem {
      rebaseDialog?.failure = problem
      return
    }
    let run = RebaseRun(onto: source.base.hash, label: source.label, head: source.headHash, steps: plan.steps(dialog.index), options: dialog.options)
    closeRebase()
    var outcome: RebaseOutcome?
    await perform(String(localized: "Rebasing")) { outcome = try await runRebase(git, run) }
    if let outcome { say(outcome.message) }
  }
}
