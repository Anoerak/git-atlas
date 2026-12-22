import AppIntents
import GitAtlasKit
import SwiftUI
import WidgetKit

// The three controls of the board, for Control Center and the menu bar. Two open the app through its link, the third only writes a
// small file the app reads before it shows a notice.
struct FetchAllControl: ControlWidget {
  var body: some ControlWidgetConfiguration {
    StaticControlConfiguration(kind: "dev.gitatlas.control.fetch") {
      ControlWidgetButton(action: OpenURLIntent(link("fetch-all"))) {
        let count = SharedStore.readSnapshot()?.repos.count ?? 0
        Label("Fetch all", systemImage: "arrow.triangle.2.circlepath")
        Text(count == 1 ? "1 repository" : "\(count) repositories")
      }
    }
    .displayName("Fetch all")
    .description("Fetch every repository Git Atlas has open.")
  }
}

struct PullsControl: ControlWidget {
  var body: some ControlWidgetConfiguration {
    StaticControlConfiguration(kind: "dev.gitatlas.control.pulls") {
      ControlWidgetButton(action: OpenURLIntent(link("pulls"))) {
        let needs = SharedStore.readSnapshot()?.needs.total ?? 0
        Label("Pull requests", systemImage: "arrow.triangle.pull")
        Text("\(needs) need you")
      }
    }
    .displayName("Pull requests")
    .description("Open the pull requests that need you.")
  }
}

struct QuietIntent: SetValueIntent {
  static let title: LocalizedStringResource = "Quiet for 1 hour"

  @Parameter(title: "Quiet") var value: Bool

  func perform() async throws -> some IntentResult {
    QuietState(until: value ? Date().addingTimeInterval(3600) : nil).write()
    return .result()
  }
}

struct QuietProvider: ControlValueProvider {
  let previewValue = false
  func currentValue() async throws -> Bool { QuietState.read().isQuiet(at: Date()) }
}

struct QuietControl: ControlWidget {
  var body: some ControlWidgetConfiguration {
    StaticControlConfiguration(kind: "dev.gitatlas.control.quiet", provider: QuietProvider()) { quiet in
      ControlWidgetToggle("Quiet for 1 hour", isOn: quiet, action: QuietIntent()) { on in
        Label(on ? "On" : "Off", systemImage: on ? "bell.slash" : "bell")
      }
    }
    .displayName("Quiet for 1 hour")
    .description("No banners and no cards that open by themselves, for an hour.")
  }
}
