import Foundation

// A commit of the result with the commits melted into it.
public struct PlanGroup: Codable, Equatable, Sendable {
  public var head: String
  public var action: RebaseAction
  public var members: [String]
  // The message the user wrote for the result, or nil when git keeps the original or combines them itself.
  public var message: String?
}

public struct PlanSummary: Codable, Equatable, Sendable {
  public var total: Int
  public var result: Int
  public var squashed: Int
  public var reworded: Int
  public var dropped: Int
  public var edits: Int
}

public func melts(_ action: RebaseAction?) -> Bool { action == .squash || action == .fixup }

extension RebasePlan {
  private func effectiveMessage(_ index: CommitIndex, head: String, members: Int) -> String? {
    guard let text = messages[head], let commit = index[head] else { return nil }
    if members > 0 { return text }
    return actions[head] == .reword && text != messageOf(commit) ? text : nil
  }

  // Dropped rows are left out; a row that melts into a commit below it joins that commit's group.
  public func groups(_ index: CommitIndex) -> [PlanGroup] {
    var result: [PlanGroup] = []
    for hash in replayOrder {
      let action = actions[hash]!
      if action == .drop { continue }
      if melts(action), !result.isEmpty { result[result.count - 1].members.append(hash) } else { result.append(PlanGroup(head: hash, action: action, members: [], message: nil)) }
    }
    return result.map { group in
      var copy = group
      copy.message = effectiveMessage(index, head: group.head, members: group.members.count)
      return copy
    }
  }

  public func steps(_ index: CommitIndex) -> [PlanStep] {
    let message = Dictionary(groups(index).map { ($0.head, $0.message) }, uniquingKeysWith: { first, _ in first })
    return replayOrder.map { PlanStep(hash: $0, action: actions[$0]!, message: message[$0] ?? nil) }
  }

  // The reason the plan cannot start, or nil.
  public func problem(_ index: CommitIndex) -> String? {
    let all = steps(index)
    if all.isEmpty { return String(localized: "There is nothing to rebase.", bundle: .module) }
    let kept = all.filter { $0.action != .drop }
    guard let first = kept.first else { return String(localized: "Every commit is dropped, so nothing would be left on the branch.", bundle: .module) }
    if melts(first.action) { return String(localized: "\(index[first.hash]?.subject ?? first.hash) has no commit below it to melt into.", bundle: .module) }
    return nil
  }

  public func summary(_ index: CommitIndex) -> PlanSummary {
    let all = groups(index)
    let steps = steps(index)
    return PlanSummary(
      total: steps.count,
      result: all.count,
      squashed: all.reduce(0) { $0 + $1.members.count },
      reworded: all.filter { $0.message != nil && $0.members.isEmpty }.count,
      dropped: steps.filter { $0.action == .drop }.count,
      edits: steps.filter { $0.action == .edit }.count)
  }
}
