import Foundation

// What the system Live Activity draws for one activity: a plain value, so the app and the sandboxed extension agree on it.
public struct LiveActivityState: Codable, Hashable, Sendable {
  public var kind: String
  public var title: String
  public var subtitle: String
  public var symbol: String
  public var count: String?
  // "alert", "running", "ok" or "info": the extension picks the colour.
  public var tint: String
}

public func liveState(_ activity: Activity) -> LiveActivityState {
  let tint: String
  switch activity.tint {
  case .alert: tint = "alert"
  case .running: tint = "running"
  case .success: tint = "ok"
  case .info: tint = "info"
  }
  return LiveActivityState(
    kind: activity.kind.rawValue, title: activity.title, subtitle: "\(activity.repoName) · \(activity.subtitle)", symbol: activity.symbol,
    count: activity.count, tint: tint)
}
