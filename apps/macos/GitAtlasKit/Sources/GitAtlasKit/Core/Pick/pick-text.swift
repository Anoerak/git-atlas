import Foundation

public func pickTitle(_ plan: PickPlan) -> String { "Cherry-pick \(shortHash(plan.hash)) onto \(plan.target)" }

public func conflictHeading(_ count: Int) -> String { "\(count) \(count == 1 ? "file would" : "files would") conflict" }

public let pickSafeNote = "Built on a copy: your working tree and the checked out branch are not touched."
public let pickCurrentNote = "The target is the checked-out branch, so git applies it in your working tree."
public let noMergeTreeNote = "This version of git cannot build the result without a checkout. Check the branch out and cherry-pick there."

// What to do instead when the result would conflict: nothing is left half done on the target.
public func conflictExplain(_ target: String) -> String {
  "Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out \(target) and cherry-pick there."
}

public func advanceText(_ plan: PickPlan, remote: String?) -> String {
  let moves = "\(plan.target) moves from \(shortHash(plan.targetTip)) to a new commit."
  return remote.map { "\(moves) \($0) stays where it is." } ?? moves
}

public func stayHint(_ uncommitted: Int) -> String {
  uncommitted > 0 ? "Nothing is checked out, so your uncommitted changes are not in the way." : "Nothing is checked out."
}

public func checkoutHint(_ uncommitted: Int) -> String {
  uncommitted > 0 ? "You will need to commit or stash your \(uncommitted) uncommitted \(uncommitted == 1 ? "change" : "changes") first." : "The branch is checked out when it is done."
}

public func pickConfirmLabel(_ plan: PickPlan) -> String { plan.current ? "Cherry-pick here" : "Cherry-pick onto \(plan.target)" }

// The message the new commit gets: the original one, and the line `git cherry-pick -x` adds.
public func pickMessage(_ message: String, hash: String, record: Bool) -> String {
  var body = message
  while let last = body.last, last.isWhitespace { body.removeLast() }
  return record ? "\(body)\n\n(cherry picked from commit \(hash))" : body
}
