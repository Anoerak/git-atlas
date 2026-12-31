import Foundation

public enum ActivityKind: String, Sendable, CaseIterable { case operation, push, checks, merged, reviewRequested }

public enum ActivityTint: String, Sendable { case alert, running, info, success }

public struct OperationBody: Equatable, Sendable {
  public var kind: OperationKind
  public var step: Int?
  public var total: Int?
  public var branch: String?
  public var onto: String?
  public var stoppedHash: String?
  public var stoppedSubject: String?
  public var files: [String]
  public var reason: RebaseReason?
}

public struct PushBody: Equatable, Sendable {
  public var branch: String?
  public var remote: String?
  public var seconds: Int?
}

public struct ChecksBody: Equatable, Sendable {
  public var number: Int
  public var title: String
  public var repo: String
  public var url: String
  public var checks: [CheckItem]
  public var counts: CheckCounts?
}

// A merged or review requested pull request: shown for a few seconds.
public struct PullBody: Equatable, Sendable {
  public var number: Int
  public var title: String
  public var repo: String
  public var url: String
  public var author: String?
  public var branch: String?
}

public enum ActivityBody: Equatable, Sendable {
  case operation(OperationBody)
  case push(PushBody)
  case checks(ChecksBody)
  case pull(PullBody)
}

// One thing that is going on, with what the notch shows of it: a compact symbol and count, and the body of the open card.
public struct Activity: Equatable, Identifiable, Sendable {
  public var id: String
  public var kind: ActivityKind
  public var repoName: String
  public var repoPath: String?
  public var title: String
  public var subtitle: String
  public var symbol: String
  public var count: String?
  public var tint: ActivityTint
  // Higher is shown first, on the left flank.
  public var urgency: Int
  // Seconds a toast stays; nil for an activity that lasts as long as its cause.
  public var lasts: TimeInterval?
  public var body: ActivityBody
}

extension Activity {
  // The words under the resting notch, as the Linux bar writes them.
  public var restLine: String { subtitle.isEmpty ? title : "\(title) · \(subtitle)" }
}

// The urgent activity on the left flank and the next one on the right; at most two are compact.
public func compactPair(_ activities: [Activity]) -> (left: Activity?, right: Activity?) {
  let ordered = activities.sorted { ($0.urgency, $1.id) > ($1.urgency, $0.id) }
  return (ordered.first, ordered.dropFirst().first)
}
