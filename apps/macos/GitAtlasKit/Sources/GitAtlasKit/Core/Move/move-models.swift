import Foundation

public enum MoveKind: String, Codable, Sendable { case same, forward, back, diverged }

public struct PlanCommit: Codable, Equatable, Sendable {
  public var hash: String
  public var subject: String
}

public struct MoveUpstream: Codable, Equatable, Sendable {
  public var name: String
  public var hash: String
}

// What moving a branch to another commit would do.
public struct MovePlan: Codable, Equatable, Sendable {
  public var branch: String
  public var current: Bool
  public var from: String
  public var to: String
  public var subject: String
  public var kind: MoveKind
  public var adds: [PlanCommit]
  public var addCount: Int
  public var leaves: [PlanCommit]
  public var leaveCount: Int
  public var upstream: MoveUpstream?
  public var uncommitted: Int
}

public let planListLength = 4
