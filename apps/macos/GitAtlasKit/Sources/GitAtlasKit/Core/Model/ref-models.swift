public enum RefKind: String, Codable, Sendable { case branch, remote, tag }

public struct RefRecord: Codable, Equatable, Sendable {
  public var fullName: String
  public var name: String
  public var kind: RefKind
  public var hash: String
  public var current: Bool
  public var upstream: String?
  public var ahead: Int
  public var behind: Int
  // Local branch whose commits are all reachable from HEAD.
  public var merged: Bool
  public var remote: String?
}

public struct StashRecord: Codable, Equatable, Sendable {
  public var ref: String
  public var hash: String
  public var base: String
  public var message: String
  public var time: Int
}

public enum BadgeKind: String, Codable, Sendable { case head, local, remote, tag, stash }

public struct RefBadge: Codable, Equatable, Sendable {
  public var label: String
  public var kind: BadgeKind
  public var both: Bool
  public var remote: String?

  public init(label: String, kind: BadgeKind, both: Bool = false, remote: String? = nil) {
    self.label = label
    self.kind = kind
    self.both = both
    self.remote = remote
  }
}

public struct HeadInfo: Codable, Equatable, Sendable {
  public var name: String?
  public var hash: String?
}

public struct RefsData: Codable, Equatable, Sendable {
  public var branches: [RefRecord]
  public var remotes: [RefRecord]
  public var remoteNames: [String]
  public var tags: [RefRecord]
  public var stashes: [StashRecord]
  public var head: HeadInfo
  // The branch that "merged" is measured against, such as "origin/main"; nil when no main branch is found.
  public var mergedBase: String? = nil
}
