import Foundation

// What the widgets, the Live Activity and the controls read. The app writes it, the sandboxed extension reads it: a few kilobytes
// of JSON in the app group, so a widget never needs git or the network.
public struct WidgetSnapshot: Codable, Equatable, Sendable {
  public static let currentVersion = 1

  public var version = WidgetSnapshot.currentVersion
  public var generatedAt: Date
  public var signedIn: Bool
  public var login: String?
  public var needs: NeedsSummary
  public var pulls: [WidgetPull]
  public var inbox: InboxSummary
  public var threads: [WidgetThread]
  public var repos: [WidgetRepo]
  public var checks: [WidgetChecks]

  public static let empty = WidgetSnapshot(
    generatedAt: .distantPast, signedIn: false, login: nil, needs: NeedsSummary(total: 0, reviews: 0, failing: 0, changesRequested: 0),
    pulls: [], inbox: InboxSummary(unread: 0, reviewRequested: 0, ciFailures: 0), threads: [], repos: [], checks: [])
}

public struct NeedsSummary: Codable, Equatable, Sendable {
  public var total: Int
  public var reviews: Int
  public var failing: Int
  public var changesRequested: Int
}

public struct InboxSummary: Codable, Equatable, Sendable {
  public var unread: Int
  public var reviewRequested: Int
  public var ciFailures: Int
}

public struct WidgetPull: Codable, Equatable, Sendable, Identifiable {
  public var number: Int
  public var title: String
  public var repo: String
  public var url: String
  public var author: String
  // "review" for one someone asked me to review, "mine" for my own.
  public var section: String
  public var checks: ChecksState
  public var review: ReviewState
  public var updatedAt: String
  public var id: String { url }
}

public struct WidgetThread: Codable, Equatable, Sendable, Identifiable {
  public var id: String
  public var repo: String
  public var title: String
  public var reason: String
  public var subjectType: String
  public var unread: Bool
  public var updatedAt: String
  public var url: String
}

public struct WidgetCheck: Codable, Equatable, Sendable, Identifiable {
  public var name: String
  public var status: String
  public var startedAt: String?
  public var completedAt: String?
  public var id: String { name }

  public var state: CheckStatus { CheckStatus(rawValue: status) ?? .queued }

  public func duration(now: Date) -> String? { CheckItem(name: name, status: state, startedAt: startedAt, completedAt: completedAt).duration(now: now) }
}

public struct WidgetChecks: Codable, Equatable, Sendable, Identifiable {
  public var number: Int
  public var title: String
  public var repo: String
  public var url: String
  public var counts: CheckCounts?
  public var rows: [WidgetCheck]
  public var id: String { url }
}

public struct WidgetRepo: Codable, Equatable, Sendable, Identifiable {
  public var name: String
  public var path: String
  public var branch: String?
  public var ahead: Int
  public var behind: Int
  public var changes: Int
  public var staged: Int
  public var headHash: String?
  public var headSubject: String?
  public var fetchedAt: Double?
  public var operation: OperationKind?
  public var step: Int?
  public var total: Int?
  public var conflicts: [String]
  public var rows: [GraphRow]
  public var laneCount: Int
  public var prNumber: Int?
  public var prChecks: CheckCounts?
  public var prReview: ReviewState?
  public var id: String { path }
}

public func encodeSnapshot(_ snapshot: WidgetSnapshot) throws -> Data {
  let encoder = JSONEncoder()
  encoder.dateEncodingStrategy = .iso8601
  encoder.outputFormatting = [.sortedKeys]
  return try encoder.encode(snapshot)
}

// A file from a newer app, or damaged, reads as no snapshot rather than as an error.
public func decodeSnapshot(_ data: Data) -> WidgetSnapshot? {
  let decoder = JSONDecoder()
  decoder.dateDecodingStrategy = .iso8601
  guard let snapshot = try? decoder.decode(WidgetSnapshot.self, from: data), snapshot.version == WidgetSnapshot.currentVersion else { return nil }
  return snapshot
}
