import Foundation

// Keeping one branch in focus: its own commits stay at full strength and the rest of the graph fades. A port of the extension's graph/focus.ts.
public let baseNames = ["main", "master", "develop", "trunk"]

// The commits reachable from `start` among the loaded rows, following every parent.
public func reachable(_ rows: [GraphRow], from start: String) -> Set<String> {
  let byHash = Dictionary(rows.map { ($0.hash, $0) }, uniquingKeysWith: { first, _ in first })
  var seen = Set<String>()
  var stack = [start]
  while let hash = stack.popLast() {
    guard let row = byHash[hash], !seen.contains(hash) else { continue }
    seen.insert(hash)
    stack.append(contentsOf: row.parents)
  }
  return seen
}

// The tip of the main branch: the local branch with a common name, which is what a branch is measured against.
public func baseTip(_ refs: RefsData) -> (name: String, hash: String)? {
  for name in baseNames {
    if let branch = refs.branches.first(where: { $0.name == name }) { return (name, branch.hash) }
  }
  return nil
}

// The commits that belong to a branch alone: what it has and the main branch does not. The main branch itself, and a branch with
// nothing of its own, light up along their first parents instead.
public func focusSet(_ rows: [GraphRow], tip: String, base: String?, isCurrent: Bool) -> Set<String> {
  var set = Set<String>()
  if let base, base != tip {
    set = reachable(rows, from: tip).subtracting(reachable(rows, from: base))
    if set.isEmpty { set.insert(tip) }
  } else {
    let byHash = Dictionary(rows.map { ($0.hash, $0) }, uniquingKeysWith: { first, _ in first })
    var row = byHash[tip]
    while let current = row, !set.contains(current.hash) {
      set.insert(current.hash)
      row = byHash[current.parents.first ?? ""]
    }
  }
  if isCurrent, rows.first?.wip != nil { set.insert(wipHash) }
  return set
}

public func focusKeys(_ hashes: Set<String>) -> Set<String> { Set(hashes.map(laneKey)) }

// The branch kept in focus, as the graph needs it.
public struct BranchFocus: Equatable, Sendable {
  public var label: String
  public var hashes: Set<String>
  public var lanes: Set<String>
  // Commits lit, without the uncommitted row, and every commit loaded.
  public var lit: Int
  public var total: Int

  public func lights(_ hash: String) -> Bool { hashes.contains(hash) }
  public var text: String { focusBarText(label: label, lit: lit, total: total) }
}

public func focusBarText(label: String, lit: Int, total: Int) -> String {
  String(localized: "Focused on \(label) · \(lit) of \(total) commits at full strength", bundle: .module)
}

// The commits of the branch a badge names, found from the row the badge sits on; nil for a tag or a stash, or when nothing is loaded.
public func planFocus(rows: [GraphRow], refs: RefsData?, label: String, kind: BadgeKind, tip: String) -> BranchFocus? {
  guard let refs, kind != .tag, kind != .stash, !rows.isEmpty else { return nil }
  let hashes = focusSet(rows, tip: tip, base: baseTip(refs)?.hash, isCurrent: kind == .head)
  let lit = hashes.contains(wipHash) ? hashes.count - 1 : hashes.count
  let total = rows.filter { $0.wip == nil }.count
  return BranchFocus(label: label, hashes: hashes, lanes: focusKeys(hashes), lit: lit, total: total)
}
