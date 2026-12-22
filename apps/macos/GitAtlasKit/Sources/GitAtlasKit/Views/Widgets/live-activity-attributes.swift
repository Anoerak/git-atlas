import ActivityKit

// ActivityKit on the Mac needs macOS 27.3, which is newer than the app's own minimum: callers check availability.
@available(macOS 27.3, *)
public struct GitAtlasActivityAttributes: ActivityAttributes {
  public typealias ContentState = LiveActivityState

  public var activityID: String

  public init(activityID: String) { self.activityID = activityID }
}
