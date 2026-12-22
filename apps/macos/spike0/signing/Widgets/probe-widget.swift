// Spike 0, signing: the sandboxed extension reads a file the non-sandboxed app wrote into the team prefixed app group,
// and shows what it read in the Live Activity pill. "nocontainer" or "unreadable" means the group does not work.
import WidgetKit
import SwiftUI
import ActivityKit

@main
struct ProbeWidgets: WidgetBundle {
  var body: some Widget { ProbeActivity() }
}

func probe() -> String {
  guard let prefix = Bundle.main.object(forInfoDictionaryKey: "SpikeTeamPrefix") as? String, !prefix.isEmpty else { return "noprefix" }
  guard let url = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: prefix + "dev.gitatlas.spike0.signing") else { return "nocontainer" }
  return (try? String(contentsOf: url.appendingPathComponent("probe.txt"), encoding: .utf8)) ?? "unreadable"
}

struct ProbeActivity: Widget {
  var body: some WidgetConfiguration {
    ActivityConfiguration(for: SpikeAttributes.self) { _ in
      Text("probe \(probe())").padding(8)
    } dynamicIsland: { _ in
      DynamicIsland {
        DynamicIslandExpandedRegion(.center) { Text(probe()) }
      } compactLeading: {
        Image(systemName: "arrow.triangle.2.circlepath")
      } compactTrailing: {
        Text(probe())
      } minimal: {
        Image(systemName: "arrow.triangle.2.circlepath")
      }
    }
  }
}
