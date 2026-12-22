import Foundation

public typealias CommitIndex = [String: RebaseCommit]

public func indexCommits(_ commits: [RebaseCommit]) -> CommitIndex {
  Dictionary(commits.map { ($0.hash, $0) }, uniquingKeysWith: { _, last in last })
}

public func messageOf(_ commit: RebaseCommit) -> String { commit.body.isEmpty ? commit.subject : "\(commit.subject)\n\n\(commit.body)" }

// The rebase as the editor holds it. `order` is what is on screen, newest first, and includes the rows git does not replay.
public struct RebasePlan: Codable, Equatable, Sendable {
  public var order: [String]
  // Every replayed commit has an action.
  public var actions: [String: RebaseAction]
  // Messages the user wrote, by the commit that holds them: the one that is reworded, or the first of a squash.
  public var messages: [String: String]

  public init(commits: [RebaseCommit], autoSquash: Bool) {
    var actions: [String: RebaseAction] = [:]
    for commit in commits where commit.kind == .pick { actions[commit.hash] = .pick }
    let plan = RebasePlan(order: commits.map(\.hash), actions: actions, messages: [:])
    self = autoSquash ? plan.autosquashed(indexCommits(commits)) : plan
  }

  init(order: [String], actions: [String: RebaseAction], messages: [String: String]) {
    self.order = order
    self.actions = actions
    self.messages = messages
  }

  public func setting(_ action: RebaseAction, for hash: String) -> RebasePlan {
    guard let current = actions[hash], current != action else { return self }
    var copy = self
    copy.actions[hash] = action
    return copy
  }

  // A nil or empty message takes the edit back.
  public func setting(message: String?, for hash: String) -> RebasePlan {
    let text = message?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
    var copy = self
    if text.isEmpty {
      guard copy.messages.removeValue(forKey: hash) != nil else { return self }
      return copy
    }
    copy.messages[hash] = text
    return copy
  }

  // Puts a row just above `before`, or at the bottom when there is none.
  public func moving(_ hash: String, before: String?) -> RebasePlan {
    if hash == before || !order.contains(hash) { return self }
    let rest = order.filter { $0 != hash }
    let at = before == nil ? rest.count : rest.firstIndex(of: before!)
    guard let at else { return self }
    let moved = Array(rest[..<at]) + [hash] + Array(rest[at...])
    if moved == order { return self }
    var copy = self
    copy.order = moved
    return copy
  }

  // The replayed rows, oldest first: the order git applies them in.
  public var replayOrder: [String] { order.filter { actions[$0] != nil }.reversed() }
}

extension RebasePlan {
  // The commit a `fixup! text` belongs to: the latest earlier one whose subject starts with the text, or whose hash does.
  private static func target(of text: String, in earlier: ArraySlice<String>, _ index: CommitIndex) -> String? {
    for hash in earlier.reversed() {
      if let commit = index[hash], commit.subject.hasPrefix(text) || commit.hash.hasPrefix(text) { return commit.hash }
    }
    return nil
  }

  // What `git rebase --autosquash` does: every `fixup!` and `squash!` commit goes right after the commit it names and melts into it.
  // The rows git does not replay keep their places.
  public func autosquashed(_ index: CommitIndex) -> RebasePlan {
    let replayed = replayOrder
    var attached: [String: [String]] = [:]
    var root: [String: String] = [:]
    var newActions = actions
    for (at, hash) in replayed.enumerated() {
      guard let found = index[hash]?.subject.wholeMatch(of: #/(fixup|squash)! (.+)/#),
        let target = Self.target(of: String(found.2), in: replayed[..<at], index) else { continue }
      let top = root[target] ?? target
      root[hash] = top
      attached[top, default: []].append(hash)
      newActions[hash] = found.1 == "squash" ? .squash : .fixup
    }
    if attached.isEmpty { return self }
    let sequence = replayed.filter { root[$0] == nil }.flatMap { [$0] + (attached[$0] ?? []) }
    var fresh = Array(sequence.reversed())[...]
    let newOrder = order.map { actions[$0] == nil ? $0 : fresh.removeFirst() }
    return RebasePlan(order: newOrder, actions: newActions, messages: messages)
  }
}
