import Foundation

public func pickTitle(_ plan: PickPlan) -> String { String(localized: "Cherry-pick \(shortHash(plan.hash)) onto \(plan.target)", bundle: .module) }

public func conflictHeading(_ count: Int) -> String { String(localized: "\(count) files would conflict", bundle: .module) }

public let pickSafeNote = String(localized: "Built on a copy: your working tree and the checked out branch are not touched.", bundle: .module)
public let pickCurrentNote = String(localized: "The target is the checked-out branch, so git applies it in your working tree.", bundle: .module)
public let noMergeTreeNote = String(localized: "This version of git cannot build the result without a checkout. Check the branch out and cherry-pick there.", bundle: .module)

// What to do instead when the result would conflict: nothing is left half done on the target.
public func conflictExplain(_ target: String) -> String {
  String(localized: "Git Atlas does not leave a half-finished cherry-pick behind. To resolve the conflict, check out \(target) and cherry-pick there.", bundle: .module)
}

public func advanceText(_ plan: PickPlan, remote: String?) -> String {
  let moves = String(localized: "\(plan.target) moves from \(shortHash(plan.targetTip)) to a new commit.", bundle: .module)
  return remote.map { String(localized: "\(moves) \($0) stays where it is.", bundle: .module) } ?? moves
}

public func stayHint(_ uncommitted: Int) -> String {
  uncommitted > 0 ? String(localized: "Nothing is checked out, so your uncommitted changes are not in the way.", bundle: .module) : String(localized: "Nothing is checked out.", bundle: .module)
}

public func checkoutHint(_ uncommitted: Int) -> String {
  uncommitted > 0 ? String(localized: "You will need to commit or stash your \(uncommitted) uncommitted changes first.", bundle: .module) : String(localized: "The branch is checked out when it is done.", bundle: .module)
}

public func pickConfirmLabel(_ plan: PickPlan) -> String { plan.current ? String(localized: "Cherry-pick here", bundle: .module) : String(localized: "Cherry-pick onto \(plan.target)", bundle: .module) }

// The message the new commit gets: the original one, and the line `git cherry-pick -x` adds.
public func pickMessage(_ message: String, hash: String, record: Bool) -> String {
  var body = message
  while let last = body.last, last.isWhitespace { body.removeLast() }
  return record ? "\(body)\n\n(cherry picked from commit \(hash))" : body
}
