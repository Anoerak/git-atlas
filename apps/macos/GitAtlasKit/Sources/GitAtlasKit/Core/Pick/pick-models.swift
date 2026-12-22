import Foundation

public struct PickFile: Codable, Equatable, Sendable {
  public var path: String
  public var additions: Int?
  public var deletions: Int?
  // Why the file cannot be applied; nil when it applies cleanly.
  public var conflict: String?
}

// What putting one commit on another branch would do, worked out on a copy without touching anything.
public struct PickPlan: Codable, Equatable, Sendable {
  // False when git is older than 2.40, which cannot build the result without a checkout.
  public var supported: Bool
  public var conflicts: [String]
  public var error: String?
  // The tree of the result when it applies cleanly.
  public var tree: String?
  public var hash: String
  public var subject: String
  public var message: String
  public var merge: Bool
  public var target: String
  public var targetTip: String
  // The target is the checked-out branch, so a normal cherry-pick does the work.
  public var current: Bool
  public var alreadyHas: Bool
  // The result would be the tree the branch already has: the same change was put there before, so a second commit would be empty.
  public var empty: Bool
  // Conflicted files first.
  public var files: [PickFile]
  public var note: String?
  public var uncommitted: Int

  // Whether the dialog can offer the pick: nothing is blocking it.
  public var usable: Bool {
    !alreadyHas && !(empty && !current) && (current || (supported && error == nil && conflicts.isEmpty))
  }
}
