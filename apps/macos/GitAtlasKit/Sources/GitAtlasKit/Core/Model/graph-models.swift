// through: a lane passing the row; into: top edge of lane `from` into the node at `to`; out: node at `from` down to lane `to`
public enum SegmentKind: String, Codable, Sendable {
  case through
  case into = "in"
  case out
}

public struct LaneSegment: Codable, Equatable, Sendable {
  public var kind: SegmentKind
  public var from: Int
  public var to: Int
  public var color: Int
  public var dashed: Bool
  // The lane key of the commit this lane is heading for, so a focused branch can light up the lane it travels in.
  public var via: String
}

public struct RowLane: Codable, Equatable, Sendable {
  public var column: Int
  public var color: Int
  public var merge: Bool
  public var segments: [LaneSegment]
}

public struct WipSummary: Codable, Equatable, Sendable {
  public var staged: Int
  public var changed: Int
  public var untracked: Int
}

public struct GraphRow: Codable, Equatable, Sendable {
  public var hash: String
  public var parents: [String]
  public var subject: String
  public var authorName: String
  // Hash of the author's email for the avatar lookup; empty when there is nothing to look up.
  public var avatar: String
  public var authorTime: Int
  public var badges: [RefBadge]
  public var lane: RowLane
  public var wip: WipSummary?
}

public struct GraphData: Codable, Equatable, Sendable {
  public var rows: [GraphRow]
  public var laneCount: Int
  public var hasMore: Bool
  public var headHash: String?
  public var headName: String?
}

public let wipHash = "wip"
