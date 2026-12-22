import ActivityKit
import GitAtlasKit
import SwiftUI
import WidgetKit

private func tintColor(_ name: String) -> Color {
  switch name {
  case "alert": .red
  case "running": .orange
  case "ok": .green
  default: .blue
  }
}

@available(macOS 27.3, *)
struct GitAtlasLiveActivity: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: GitAtlasActivityAttributes.self) { context in
      ActivityCard(state: context.state)
    } dynamicIsland: { context in
      DynamicIsland {
        DynamicIslandExpandedRegion(.leading) { Image(systemName: context.state.symbol).foregroundStyle(tintColor(context.state.tint)) }
        DynamicIslandExpandedRegion(.center) { ActivityLines(state: context.state) }
        DynamicIslandExpandedRegion(.trailing) { if let count = context.state.count { Text(count).font(.headline).monospacedDigit() } }
      } compactLeading: {
        Image(systemName: context.state.symbol).foregroundStyle(tintColor(context.state.tint))
      } compactTrailing: {
        if let count = context.state.count { Text(count).monospacedDigit() }
      } minimal: {
        Image(systemName: context.state.symbol).foregroundStyle(tintColor(context.state.tint))
      }
    }
  }
}

struct ActivityLines: View {
  var state: LiveActivityState

  var body: some View {
    VStack(alignment: .leading, spacing: 2) {
      Text(state.title).font(.system(size: 13, weight: .semibold)).lineLimit(1)
      Text(state.subtitle).font(.system(size: 11)).foregroundStyle(.secondary).lineLimit(1)
    }
  }
}

struct ActivityCard: View {
  var state: LiveActivityState

  var body: some View {
    HStack(spacing: 10) {
      Image(systemName: state.symbol).font(.system(size: 18)).foregroundStyle(tintColor(state.tint)).frame(width: 24)
      ActivityLines(state: state)
      Spacer(minLength: 4)
      if let count = state.count { Text(count).font(.system(size: 17, weight: .bold)).monospacedDigit() }
    }.padding(12)
  }
}
