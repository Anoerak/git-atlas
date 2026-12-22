import Foundation

// How moving a branch from its tip to another commit would look, judged from the rows that are loaded. A port of the extension's graph/relation.ts.
public enum BranchRelation: Equatable, Sendable {
  case same
  case forward(count: Int)
  case back(count: Int)
  case diverged
}

// nil when one of the two commits is not among the rows.
public func relate(_ rows: [GraphRow], tip: String, target: String) -> BranchRelation? {
  if tip == target { return .same }
  guard rows.contains(where: { $0.hash == tip }), rows.contains(where: { $0.hash == target }) else { return nil }
  let fromTip = reachable(rows, from: tip)
  let fromTarget = reachable(rows, from: target)
  if fromTarget.contains(tip) { return .forward(count: fromTarget.filter { !fromTip.contains($0) }.count) }
  if fromTip.contains(target) { return .back(count: fromTip.filter { !fromTarget.contains($0) }.count) }
  return .diverged
}

// What the pointer shows while a branch label is dragged over a commit; the words of the extension's drag tip.
public struct DragHint: Equatable, Sendable {
  public var title: String
  public var text: String
}

private func noun(_ count: Int) -> String { "\(count) \(count == 1 ? "commit" : "commits")" }

public func dragHint(branch: String, relation: BranchRelation?) -> DragHint? {
  switch relation {
  case .same?: nil
  case .forward(let count)?: DragHint(title: "Fast-forward", text: "adds \(noun(count)) · drop to confirm")
  case .back(let count)?: DragHint(title: "Moves the branch back", text: "\(noun(count)) leave \(branch) · drop to confirm")
  case .diverged?: DragHint(title: "Not a fast-forward", text: "drop to see what changes")
  case nil: DragHint(title: "Move \(branch) here", text: "drop to see what changes")
  }
}
