import WidgetKit
import SwiftUI
import ActivityKit

@main
struct SpikeWidgets: WidgetBundle {
  var body: some Widget { SpikeActivity() }
}

struct SpikeActivity: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: SpikeAttributes.self) { context in
      HStack { Image(systemName: "arrow.triangle.2.circlepath"); Text("\(context.attributes.repo): \(context.state.label) \(context.state.done)/\(context.state.total)") }.padding(8)
    } dynamicIsland: { context in
      DynamicIsland {
        DynamicIslandExpandedRegion(.center) { Text("\(context.state.label) \(context.state.done)/\(context.state.total)") }
      } compactLeading: {
        Image(systemName: "arrow.triangle.2.circlepath")
      } compactTrailing: {
        Text("\(context.state.done)/\(context.state.total)")
      } minimal: {
        Image(systemName: "arrow.triangle.2.circlepath")
      }
    }
  }
}
