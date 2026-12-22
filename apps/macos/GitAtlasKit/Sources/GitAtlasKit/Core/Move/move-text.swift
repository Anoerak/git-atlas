import Foundation

public func moveTitle(_ plan: MovePlan) -> String { "Move \(plan.branch) to \(shortHash(plan.to))" }

public func isForward(_ plan: MovePlan) -> Bool { plan.kind == .forward }

// The checked-out branch is moved with a merge, so it can only go forward; anything else is a reset.
public func isBlocked(_ plan: MovePlan) -> Bool { plan.kind == .same || (plan.current && plan.kind != .forward) }

func planCommits(_ count: Int) -> String { "\(count) \(count == 1 ? "commit" : "commits")" }

public struct MoveHeadline: Equatable, Sendable {
  public var ok: Bool
  public var text: String
  public var note: String
}

public func moveHeadline(_ plan: MovePlan) -> MoveHeadline {
  switch plan.kind {
  case .forward: MoveHeadline(ok: true, text: "Fast-forward", note: "the branch only moves ahead")
  case .back: MoveHeadline(ok: false, text: "Moves the branch back", note: "\(planCommits(plan.leaveCount)) would no longer be on it")
  case .diverged: MoveHeadline(ok: false, text: "Not a fast-forward", note: "\(planCommits(plan.leaveCount)) would no longer be on it")
  case .same: MoveHeadline(ok: false, text: "The branch is already here", note: "")
  }
}

public func moveCheckoutRow(_ plan: MovePlan) -> String {
  if !plan.current { return "Not checked out here, so your working tree is not touched" }
  if plan.kind == .forward { return "The branch is checked out, so your files are updated. Uncommitted changes are kept, and git stops if they are in the way." }
  return "The branch is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere."
}

public func moveUpstreamRow(_ plan: MovePlan) -> String? {
  guard let upstream = plan.upstream else { return nil }
  let stays = "\(upstream.name) stays at \(shortHash(upstream.hash))"
  return plan.kind == .forward && upstream.hash == plan.from ? "\(stays), the branch will be \(plan.addCount) ahead of it" : stays
}

public func moveListHeading(_ plan: MovePlan) -> String {
  plan.kind == .forward
    ? "\(planCommits(plan.addCount)) \(plan.addCount == 1 ? "is" : "are") added to the branch"
    : "\(planCommits(plan.leaveCount)) would leave the branch, and stay in the reflog for a while"
}

public func moveOldPositionNote(_ plan: MovePlan) -> String { "The old position, \(shortHash(plan.from)), stays in the branch reflog." }

public func moveConfirmLabel(_ plan: MovePlan) -> String { isForward(plan) ? "Move branch" : "Move branch anyway" }
