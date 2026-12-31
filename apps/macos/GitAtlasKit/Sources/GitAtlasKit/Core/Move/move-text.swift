import Foundation

public func moveTitle(_ plan: MovePlan) -> String { String(localized: "Move \(plan.branch) to \(shortHash(plan.to))", bundle: .module) }

public func isForward(_ plan: MovePlan) -> Bool { plan.kind == .forward }

// The checked-out branch is moved with a merge, so it can only go forward; anything else is a reset.
public func isBlocked(_ plan: MovePlan) -> Bool { plan.kind == .same || (plan.current && plan.kind != .forward) }


public struct MoveHeadline: Equatable, Sendable {
  public var ok: Bool
  public var text: String
  public var note: String
}

public func moveHeadline(_ plan: MovePlan) -> MoveHeadline {
  switch plan.kind {
  case .forward: MoveHeadline(ok: true, text: "Fast-forward", note: String(localized: "the branch only moves ahead", bundle: .module))
  case .back: MoveHeadline(ok: false, text: String(localized: "Moves the branch back", bundle: .module), note: String(localized: "\(commitsText(plan.leaveCount)) would no longer be on it", bundle: .module))
  case .diverged: MoveHeadline(ok: false, text: String(localized: "Not a fast-forward", bundle: .module), note: String(localized: "\(commitsText(plan.leaveCount)) would no longer be on it", bundle: .module))
  case .same: MoveHeadline(ok: false, text: String(localized: "The branch is already here", bundle: .module), note: "")
  }
}

public func moveCheckoutRow(_ plan: MovePlan) -> String {
  if !plan.current { return String(localized: "Not checked out here, so your working tree is not touched", bundle: .module) }
  if plan.kind == .forward { return String(localized: "The branch is checked out, so your files are updated. Uncommitted changes are kept, and git stops if they are in the way.", bundle: .module) }
  return String(localized: "The branch is checked out, so it can only move forward from here. Use Reset in the commit menu to go elsewhere.", bundle: .module)
}

public func moveUpstreamRow(_ plan: MovePlan) -> String? {
  guard let upstream = plan.upstream else { return nil }
  let stays = String(localized: "\(upstream.name) stays at \(shortHash(upstream.hash))", bundle: .module)
  return plan.kind == .forward && upstream.hash == plan.from ? String(localized: "\(stays), the branch will be \(plan.addCount) ahead of it", bundle: .module) : stays
}

public func moveListHeading(_ plan: MovePlan) -> String {
  plan.kind == .forward
    ? String(localized: "\(plan.addCount) commits are added to the branch", bundle: .module)
    : String(localized: "\(commitsText(plan.leaveCount)) would leave the branch, and stay in the reflog for a while", bundle: .module)
}

public func moveOldPositionNote(_ plan: MovePlan) -> String { String(localized: "The old position, \(shortHash(plan.from)), stays in the branch reflog.", bundle: .module) }

public func moveConfirmLabel(_ plan: MovePlan) -> String { isForward(plan) ? String(localized: "Move branch", bundle: .module) : String(localized: "Move branch anyway", bundle: .module) }
