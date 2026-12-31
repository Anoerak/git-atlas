public enum ReflogKind: String, Codable, Sendable {
  case commit, amend, merge, pull, rebase, reset
  case cherryPick = "cherry-pick"
  case revert, checkout, other
}

public extension ReflogKind {
  var label: String {
    switch self {
    case .commit: String(localized: "Commit", bundle: .module)
    case .amend: String(localized: "Amend", bundle: .module)
    case .merge: String(localized: "Merge", bundle: .module)
    case .pull: String(localized: "Pull", bundle: .module)
    case .rebase: String(localized: "Rebase", bundle: .module)
    case .reset: String(localized: "Reset", bundle: .module)
    case .cherryPick: String(localized: "Cherry-pick", bundle: .module)
    case .revert: String(localized: "Revert", bundle: .module)
    case .checkout: String(localized: "Checkout", bundle: .module)
    case .other: String(localized: "Other", bundle: .module)
    }
  }
}

public struct ReflogEntry: Codable, Sendable, Equatable {
  public var hash: String
  // Unix seconds.
  public var time: Int
  // What git wrote, such as "commit: Fix the bug".
  public var subject: String
  public var kind: ReflogKind
  // The branch HEAD was on after this entry; nil while HEAD was detached, as it is during a rebase.
  public var branch: String?
  // The checked-out branch can be put back to this entry.
  public var restorable: Bool

  // The subject without the words the kind label already says.
  public var text: String { reflogEntryText(kind, subject) }
}

// soft keeps the undone changes staged, keep puts the files back too, checkout switches back to where HEAD was.
public enum UndoMode: String, Codable, Sendable { case soft, keep, checkout }

public struct UndoPlan: Codable, Sendable, Equatable {
  public var mode: UndoMode
  public var title: String
  public var detail: String
  // Where HEAD ends up; for a checkout, the commit to detach at when `ref` no longer exists.
  public var hash: String
  // The branch a checkout goes back to; nil when HEAD was detached.
  public var ref: String?
}

public struct ReflogData: Sendable, Equatable {
  // The checked-out branch; nil when HEAD is detached.
  public var branch: String?
  public var entries: [ReflogEntry]
  public var undo: UndoPlan?
  // Why there is nothing to undo.
  public var undoReason: String?
}

public let reflogLimit = 200
