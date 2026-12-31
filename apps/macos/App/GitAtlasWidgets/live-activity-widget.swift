import ActivityKit
import GitAtlasKit
import SwiftUI
import WidgetKit

@available(macOS 27.3, *)
struct GitAtlasLiveActivity: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: GitAtlasActivityAttributes.self) { context in
      LiveActivityCard(state: context.state)
    } dynamicIsland: { context in
      DynamicIsland {
        DynamicIslandExpandedRegion(.leading) { Image(systemName: context.state.symbol).foregroundStyle(liveTintColor(context.state.tint)) }
        DynamicIslandExpandedRegion(.center) { LiveActivityLines(state: context.state) }
        DynamicIslandExpandedRegion(.trailing) { if let count = context.state.count { Text(count).font(.headline).monospacedDigit() } }
      } compactLeading: {
        Image(systemName: context.state.symbol).foregroundStyle(liveTintColor(context.state.tint))
      } compactTrailing: {
        if let count = context.state.count { Text(count).monospacedDigit() }
      } minimal: {
        Image(systemName: context.state.symbol).foregroundStyle(liveTintColor(context.state.tint))
      }
    }
  }
}
