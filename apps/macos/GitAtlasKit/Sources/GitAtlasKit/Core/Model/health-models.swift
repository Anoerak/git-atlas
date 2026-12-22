import Foundation

// A branch with no commit for this many days counts as stale.
public let staleDays = 90

public enum HealthKind: String, Sendable { case branch, remote }

public struct HealthBranch: Equatable, Sendable, Identifiable {
  public var fullName: String
  // As the graph names it: "feature/x", or "origin/feature/x" for a remote branch.
  public var name: String
  public var kind: HealthKind
  public var remote: String?
  public var hash: String
  public var time: Int
  public var author: String
  // Commits the branch has that the base does not, and the other way round; nil when git cannot count them.
  public var ahead: Int?
  public var behind: Int?
  public var upstream: String?
  // Every commit of the branch is in the base.
  public var merged: Bool
  // The remote branch this one tracked has been deleted.
  public var gone: Bool
  public var stale: Bool
  // A local branch with commits the base does not have, and no remote branch to hold them.
  public var localOnly: Bool
  // Why the branch cannot be deleted from here; nil when it can.
  public var protectedReason: String?

  public var id: String { fullName }
  public var isDeletable: Bool { protectedReason == nil }
}

public struct HealthData: Equatable, Sendable {
  // The ref the branches are compared with, such as origin/main; nil when the repository has no main branch.
  public var base: String?
  public var branches: [HealthBranch]
}

// What the delete action needs to know about each branch the dialog ticked.
public struct DeleteItem: Equatable, Sendable {
  public var name: String
  public var hash: String
  public var remote: String?
  // The branch has commits the base does not.
  public var unmerged: Bool

  public init(name: String, hash: String, remote: String?, unmerged: Bool) {
    (self.name, self.hash, self.remote, self.unmerged) = (name, hash, remote, unmerged)
  }

  public init(_ branch: HealthBranch) {
    self.init(name: branch.name, hash: branch.hash, remote: branch.remote, unmerged: !branch.merged)
  }
}
