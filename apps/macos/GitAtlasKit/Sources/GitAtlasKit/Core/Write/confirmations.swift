import Foundation

// What a confirmation says before an action that is hard to take back, written once so the window and the notch ask the same thing.
public struct Confirmation: Sendable, Equatable {
  public var question: String
  public var action: String
  public var detail: String?
}

// A full hash is shown short.
private func label(_ ref: String) -> String { isFullHash(ref) ? shortHash(ref) : ref }

public enum Confirm {
  public static func deleteBranch(_ name: String) -> Confirmation { Confirmation(question: "Delete branch \(name)?", action: "Delete") }

  public static func deleteUnmergedBranch(_ name: String) -> Confirmation {
    Confirmation(question: "\(name) has commits that are not merged anywhere else.", action: "Delete anyway",
                 detail: "The commits stay in the reflog for a while, but no branch will point to them.")
  }

  public static func deleteRemoteBranch(remote: String, branch: String) -> Confirmation {
    Confirmation(question: "Delete \(branch) from \(remote)?", action: "Delete", detail: "This removes the branch on the remote for everyone.")
  }

  public static func forcePush(_ branch: String) -> Confirmation {
    Confirmation(question: "Force push \(branch)?", action: "Force push",
                 detail: "The branch was rewritten here (by a rebase or a reset), so the remote copy has to be replaced. Git Atlas pushes with --force-with-lease: it refuses if somebody else pushed since your last fetch.")
  }

  public static func rebase(branch: String, onto: String) -> Confirmation {
    Confirmation(question: "Rebase \(branch) onto \(label(onto))?", action: "Rebase",
                 detail: "Rebasing rewrites the commits of this branch. If it was already pushed you will need to force-push it.")
  }

  public static func cherryPick(_ hash: String, isMerge: Bool) -> Confirmation {
    Confirmation(question: "Cherry-pick \(shortHash(hash)) onto the current branch?", action: "Cherry-pick",
                 detail: isMerge ? "This is a merge commit, so the changes are taken relative to its first parent." : nil)
  }

  public static func revert(_ hash: String, isMerge: Bool) -> Confirmation {
    Confirmation(question: "Revert \(shortHash(hash))?", action: "Revert",
                 detail: isMerge ? "This is a merge commit, so it is reverted relative to its first parent." : "A new commit that undoes it is created.")
  }

  public static func hardReset(branch: String, hash: String) -> Confirmation {
    Confirmation(question: "Hard reset \(branch) to \(shortHash(hash))?", action: "Hard reset",
                 detail: "Uncommitted changes in tracked files are lost. Commits that are no longer on the branch stay in the reflog for a while.")
  }

  public static func deleteTag(_ name: String) -> Confirmation {
    Confirmation(question: "Delete tag \(name)?", action: "Delete", detail: "Only the local tag is deleted. A copy on a remote stays there.")
  }

  public static func dropStash(_ ref: String) -> Confirmation {
    Confirmation(question: "Drop \(ref)?", action: "Drop", detail: "The stashed changes are deleted.")
  }

  public static func undo(_ plan: UndoPlan) -> Confirmation { Confirmation(question: "\(plan.title)?", action: "Undo", detail: plan.detail) }

  public static func restore(_ plan: RestorePlan) -> Confirmation {
    Confirmation(question: "Put \(plan.branch) back to \(shortHash(plan.hash))?", action: "Restore", detail: plan.detail)
  }

  // The body names the files (up to eight) and says what cannot be undone.
  public static func discard(_ targets: [DiscardTarget]) -> Confirmation {
    let question = targets.count == 1 ? "Discard changes to \(targets[0].path)?" : "Discard changes to \(targets.count) files?"
    var detail = "This cannot be undone."
    if targets.contains(where: \.added) { detail = "New files are deleted. " + detail }
    else if targets.contains(where: \.untracked) { detail = "Untracked files are deleted. " + detail }
    if targets.count > 1 {
      var names = targets.prefix(8).map { target in
        if target.untracked { "\(target.path) (untracked)" } else if target.added { "\(target.path) (new)" } else { target.path }
      }
      if targets.count > 8 { names.append("and \(targets.count - 8) more") }
      detail = names.joined(separator: "\n") + "\n\n" + detail
    }
    return Confirmation(question: question, action: "Discard", detail: detail)
  }
}
