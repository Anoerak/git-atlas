import Foundation

public enum ChecksState: String, Codable, Sendable, CaseIterable { case success, failure, pending, none }
public enum ReviewState: String, Codable, Sendable, CaseIterable { case approved, changesRequested, required, none }
public enum MergeableState: String, Codable, Sendable { case mergeable, conflicting, unknown }

public struct CheckCounts: Codable, Sendable, Equatable {
  public var passed: Int
  public var failed: Int
  public var pending: Int
}

public struct PullRequest: Codable, Sendable, Equatable, Identifiable {
  public var number: Int
  public var title: String
  public var url: String
  public var repo: String
  public var isDraft: Bool
  public var createdAt: String
  public var updatedAt: String
  public var author: String
  public var authorIsBot: Bool
  public var branch: String
  public var isCrossRepository: Bool
  public var labels: [String]
  public var mergeable: MergeableState
  public var checks: ChecksState
  public var checkCounts: CheckCounts?
  public var review: ReviewState
  public var hasPendingReviewRequests: Bool
  // The author's picture address, when GitHub sent one.
  public var authorAvatar: String?

  public var id: String { url }
}

// GitHub sends whole seconds, a few fixtures send fractions.
public func parseTimestamp(_ text: String) -> Date? {
  (try? Date(text, strategy: .iso8601)) ?? (try? Date(text, strategy: Date.ISO8601FormatStyle(includingFractionalSeconds: true)))
}

// 12m, 3h, 2d: the age column of the tables.
public func formatAge(_ timestamp: String, now: Date) -> String {
  guard let date = parseTimestamp(timestamp) else { return "" }
  let elapsed = max(0, now.timeIntervalSince(date))
  if elapsed < 3600 { return "\(Int(elapsed / 60))m" }
  if elapsed < 86400 { return "\(Int(elapsed / 3600))h" }
  return "\(Int(elapsed / 86400))d"
}
