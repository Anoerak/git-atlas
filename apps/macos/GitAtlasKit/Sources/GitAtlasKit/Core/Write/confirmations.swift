import Foundation

// What a confirmation says before an action that is hard to take back, written once so the window and the notch ask the same thing.
public struct Confirmation: Sendable, Equatable {
  public var question: String
  public var action: String
  public var detail: String?
  // Set where saying yes throws something away, so the question looks like a warning.
  public var destructive = false
  // Set where Return must not say yes.
  public var cautious = false
}

// A full hash is shown short.
private func label(_ ref: String) -> String { isFullHash(ref) ? shortHash(ref) : ref }

public enum Confirm {
  public static func deleteBranch(_ name: String) -> Confirmation { Confirmation(question: String(localized: "Delete branch \(name)?", bundle: .module), action: String(localized: "Delete", bundle: .module), destructive: true) }

  public static func deleteUnmergedBranch(_ name: String) -> Confirmation {
    Confirmation(question: String(localized: "\(name) has commits that are not merged anywhere else.", bundle: .module), action: String(localized: "Delete anyway", bundle: .module),
                 detail: String(localized: "The commits stay in the reflog for a while, but no branch will point to them.", bundle: .module), destructive: true)
  }

  public static func deleteRemoteBranch(remote: String, branch: String) -> Confirmation {
    Confirmation(question: String(localized: "Delete \(branch) from \(remote)?", bundle: .module), action: String(localized: "Delete", bundle: .module), detail: String(localized: "This removes the branch on the remote for everyone.", bundle: .module), destructive: true)
  }

  public static func forcePush(_ branch: String) -> Confirmation {
    Confirmation(question: String(localized: "Force push \(branch)?", bundle: .module), action: String(localized: "Force push", bundle: .module),
                 detail: String(localized: "The branch was rewritten here (by a rebase or a reset), so the remote copy has to be replaced. Git Atlas pushes with --force-with-lease: it refuses if somebody else pushed since your last fetch.", bundle: .module), destructive: true)
  }

  public static func rebase(branch: String, onto: String) -> Confirmation {
    Confirmation(question: String(localized: "Rebase \(branch) onto \(label(onto))?", bundle: .module), action: String(localized: "Rebase", bundle: .module),
                 detail: String(localized: "Rebasing rewrites the commits of this branch. If it was already pushed you will need to force-push it.", bundle: .module))
  }

  public static func cherryPick(_ hash: String, isMerge: Bool) -> Confirmation {
    Confirmation(question: String(localized: "Cherry-pick \(shortHash(hash)) onto the current branch?", bundle: .module), action: String(localized: "Cherry-pick", bundle: .module),
                 detail: isMerge ? String(localized: "This is a merge commit, so the changes are taken relative to its first parent.", bundle: .module) : nil)
  }

  public static func revert(_ hash: String, isMerge: Bool) -> Confirmation {
    Confirmation(question: String(localized: "Revert \(shortHash(hash))?", bundle: .module), action: String(localized: "Revert", bundle: .module),
                 detail: isMerge ? String(localized: "This is a merge commit, so it is reverted relative to its first parent.", bundle: .module) : String(localized: "A new commit that undoes it is created.", bundle: .module))
  }

  public static func hardReset(branch: String, hash: String) -> Confirmation {
    Confirmation(question: String(localized: "Hard reset \(branch) to \(shortHash(hash))?", bundle: .module), action: String(localized: "Hard reset", bundle: .module),
                 detail: String(localized: "Uncommitted changes in tracked files are lost. Commits that are no longer on the branch stay in the reflog for a while.", bundle: .module), destructive: true)
  }

  public static func deleteTag(_ name: String) -> Confirmation {
    Confirmation(question: String(localized: "Delete tag \(name)?", bundle: .module), action: String(localized: "Delete", bundle: .module), detail: String(localized: "Only the local tag is deleted. A copy on a remote stays there.", bundle: .module), destructive: true)
  }

  public static func removeFromHistory(_ plan: RemovalPlan) -> Confirmation {
    var lines = plan.paths.prefix(5).map { $0 }
    if plan.paths.count > 5 { lines.append("…") }
    lines += ["", String(localized: "Every commit from the first one that has it gets a new id. The file stays in your folder.", bundle: .module)]
    return Confirmation(question: String(localized: "Remove from the whole history?", bundle: .module), action: String(localized: "Remove", bundle: .module),
                        detail: lines.joined(separator: "\n"), destructive: true, cautious: true)
  }

  public static func forcePushRemoval(_ pending: PendingRemoval) -> Confirmation {
    var lines = (pending.remoteBranches + pending.tags).prefix(8).map { $0 }
    if pending.remoteBranches.count + pending.tags.count > 8 { lines.append("…") }
    lines += ["", String(localized: "This replaces them on the remote. Others have to clone again or reset, or they can push the old commits back.", bundle: .module)]
    return Confirmation(question: String(localized: "Force push the new history?", bundle: .module), action: String(localized: "Force push", bundle: .module),
                        detail: lines.joined(separator: "\n"), destructive: true, cautious: true)
  }

  public static func giveUpRemovalPush() -> Confirmation {
    Confirmation(question: String(localized: "Give up the force push?", bundle: .module), action: String(localized: "Give up", bundle: .module),
                 detail: String(localized: "The remote keeps the old history, with the file. Pulling would bring it back.", bundle: .module), destructive: true, cautious: true)
  }

  public static func purgeRemoved() -> Confirmation {
    Confirmation(question: String(localized: "Delete the old commits from this Mac?", bundle: .module), action: String(localized: "Delete", bundle: .module),
                 detail: String(localized: "This also clears the undo history of every branch, so Lost and Found will find nothing from before.", bundle: .module),
                 destructive: true, cautious: true)
  }

  public static func pullAfterRemoval() -> Confirmation {
    Confirmation(question: String(localized: "Pull and bring the removed file back?", bundle: .module), action: String(localized: "Pull anyway", bundle: .module),
                 detail: String(localized: "The remote still has the old history. Force push it first, from Remove a File from History.", bundle: .module),
                 destructive: true, cautious: true)
  }

  public static func commitSecrets(_ findings: [SecretFinding]) -> Confirmation {
    let files = secretsByFile(findings)
    var lines = files.prefix(5).map { file in "\(file.path): \(file.findings.map(\.kind.title).joined(separator: ", "))" }
    if files.count > 5 { lines.append("…") }
    lines += ["", String(localized: "A secret that is pushed should be treated as leaked and revoked.", bundle: .module)]
    return Confirmation(question: String(localized: "Commit what looks like a secret?", bundle: .module), action: String(localized: "Commit anyway", bundle: .module),
                        detail: lines.joined(separator: "\n"), destructive: true, cautious: true)
  }

  public static func dropStash(_ ref: String) -> Confirmation {
    Confirmation(question: String(localized: "Drop \(ref)?", bundle: .module), action: String(localized: "Drop", bundle: .module), detail: String(localized: "The stashed changes are deleted.", bundle: .module), destructive: true)
  }

  public static func undo(_ plan: UndoPlan) -> Confirmation { Confirmation(question: "\(plan.title)?", action: String(localized: "Undo", bundle: .module), detail: plan.detail) }

  public static func restore(_ plan: RestorePlan) -> Confirmation {
    Confirmation(question: String(localized: "Put \(plan.branch) back to \(shortHash(plan.hash))?", bundle: .module), action: String(localized: "Restore", bundle: .module), detail: plan.detail)
  }

  // The body names the files (up to eight) and says what cannot be undone.
  public static func discard(_ targets: [DiscardTarget]) -> Confirmation {
    let question = targets.count == 1 ? String(localized: "Discard changes to \(targets[0].path)?", bundle: .module) : String(localized: "Discard changes to \(targets.count) files?", bundle: .module)
    var detail = String(localized: "This cannot be undone.", bundle: .module)
    if targets.contains(where: \.added) { detail = String(localized: "New files are deleted. ", bundle: .module) + detail }
    else if targets.contains(where: \.untracked) { detail = String(localized: "Untracked files are deleted. ", bundle: .module) + detail }
    if targets.count > 1 {
      var names = targets.prefix(8).map { target in
        if target.untracked { "\(target.path) (untracked)" } else if target.added { "\(target.path) (new)" } else { target.path }
      }
      if targets.count > 8 { names.append(String(localized: "and \(targets.count - 8) more", bundle: .module)) }
      detail = names.joined(separator: "\n") + "\n\n" + detail
    }
    return Confirmation(question: question, action: String(localized: "Discard", bundle: .module), detail: detail, destructive: true)
  }
}
