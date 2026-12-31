import Foundation

public enum RowKind: String, Sendable { case step, locked }
public enum RowStatus: String, Sendable { case ok, warn, none }

// What one line of the editor shows, worked out from the plan so the page only has to draw it.
public struct RowModel: Equatable, Sendable, Identifiable {
  public var hash: String
  public var kind: RowKind
  public var action: RebaseAction?
  public var subject: String
  // The message was rewritten, by a reword or by the result of a squash.
  public var edited: Bool
  // The line under the subject, or nil for the commit's own file counts.
  public var note: String?
  public var warn: Bool
  public var status: RowStatus
  // The lane joins this row to its neighbour: a squash melts a commit into the one below it.
  public var joinUp: Bool
  public var joinDown: Bool
  public var id: String { hash }
}

private func conflictNote(_ files: [String]) -> String {
  let shown = files.prefix(2).joined(separator: ", ")
  let named = files.count > 2 ? "\(shown) \(andMoreText(files.count - 2))" : shown
  return String(localized: "Would conflict in \(named)", bundle: .module)
}

private func stepNote(_ hash: String, group: PlanGroup?, owner: [String: PlanGroup], index: CommitIndex, action: RebaseAction) -> String? {
  if let owning = owner[hash], owning.head != hash {
    let into = index[owning.head]?.subject ?? String(owning.head.prefix(7))
    return action == .fixup ? String(localized: "Melted into \(into)", bundle: .module) : String(localized: "Squashed into \(into)", bundle: .module)
  }
  if let group, !group.members.isEmpty { return String(localized: "Result of \(group.members.count + 1) commits", bundle: .module) }
  return nil
}

extension RebasePlan {
  public func rows(_ index: CommitIndex, check: RebaseCheck?, ontoLabel: String) -> [RowModel] {
    let all = groups(index)
    let byHead = Dictionary(all.map { ($0.head, $0) }, uniquingKeysWith: { first, _ in first })
    var owner: [String: PlanGroup] = [:]
    for group in all { for hash in [group.head] + group.members { owner[hash] = group } }
    let checks = Dictionary((check?.steps ?? []).map { ($0.hash, $0) }, uniquingKeysWith: { first, _ in first })

    var rows = order.map { hash -> RowModel in
      let commit = index[hash]!
      guard let action = actions[hash] else {
        let note = commit.kind == .merge ? String(localized: "Not replayed: the branch is rebuilt on \(ontoLabel), so this merge is not needed", bundle: .module) : String(localized: "Not replayed: \(ontoLabel) already has this change", bundle: .module)
        return RowModel(hash: hash, kind: .locked, action: nil, subject: commit.subject, edited: false, note: note, warn: false, status: .none, joinUp: false, joinDown: false)
      }
      let group = byHead[hash]
      let message = group?.message
      let trial = checks[hash]
      let conflict = trial?.state == .conflict
      return RowModel(
        hash: hash, kind: .step, action: action, subject: message.map { splitMessage($0).subject } ?? commit.subject, edited: message != nil,
        note: conflict ? conflictNote(trial!.files) : stepNote(hash, group: group, owner: owner, index: index, action: action),
        warn: conflict, status: conflict ? .warn : trial?.state == .ok ? .ok : .none, joinUp: false, joinDown: melts(action))
    }
    for at in rows.indices { rows[at].joinUp = at > 0 && rows[at - 1].joinDown }
    return rows
  }
}
