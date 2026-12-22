import Foundation

public enum RebaseAction: String, Codable, Sendable, CaseIterable { case pick, reword, edit, squash, fixup, drop }

// `merge` is a merge commit and `upstream` one whose change the base already has under another hash; git replays neither.
public enum RebaseKind: String, Codable, Sendable { case pick, merge, upstream }

public struct RebaseCommit: Codable, Equatable, Sendable, Identifiable {
  public var hash: String
  public var subject: String
  public var body: String
  public var authorName: String
  public var authorEmail: String
  public var authorTime: Int
  public var avatar: String
  public var kind: RebaseKind
  // The branch's upstream already has it, so changing it means a force push.
  public var pushed: Bool
  public var files: Int
  public var additions: Int
  public var deletions: Int
  public var badges: [RefBadge]
  public var id: String { hash }
}

// One line of the todo, in the order git replays them (oldest first).
public struct PlanStep: Codable, Equatable, Sendable {
  public var hash: String
  public var action: RebaseAction
  // The whole message when the user edited it, else nil and git keeps the original.
  public var message: String?
}

public enum StepState: String, Codable, Sendable { case ok, conflict, unchecked, skipped }

public struct StepCheck: Codable, Equatable, Sendable {
  public var hash: String
  // `unchecked` follows the first conflict: git would have stopped before it.
  public var state: StepState
  public var files: [String]
}

public struct RebaseCheck: Codable, Equatable, Sendable {
  // False when git is older than 2.40, which cannot try a replay without a checkout.
  public var supported: Bool
  public var steps: [StepCheck]
  public var error: String?
}

public struct RebaseOptions: Equatable, Sendable {
  public var autostash: Bool
  public var backup: Bool
  public init(autostash: Bool, backup: Bool) { self.autostash = autostash; self.backup = backup }
}

public let maxRebaseCommits = 300
