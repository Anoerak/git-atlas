import GitAtlasKit
import SwiftUI

// A row with a line of explanation under its label.
struct HintedToggle: View {
  let title: String
  let hint: String?
  @Binding var isOn: Bool

  var body: some View {
    Toggle(isOn: $isOn) {
      VStack(alignment: .leading, spacing: 1) {
        Text(title)
        if let hint { Text(hint).font(.caption).foregroundStyle(.secondary) }
      }
    }
  }
}

// Who draws the activities, and which kinds there are; the Live Activities group of the Settings board.
struct ActivitiesSection: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.activitiesIn, store: AppDefaults.store) private var activitiesIn = ActivityPlacement.notch.rawValue

  @AppStorage(StoreKey.notchLine, store: AppDefaults.store) private var line = true

  private static let kinds: [(ActivityKind, String, String?)] = [
    (.operation, "Rebase, merge or cherry-pick stopped", "Opens by itself for 4 seconds"),
    (.push, "Push in progress", nil),
    (.checks, "Checks running on my pull requests", nil),
    (.merged, "Pull request merged", "Flashes for 6 seconds"),
    (.reviewRequested, "Review requested", "Flashes for 6 seconds"),
  ]

  var body: some View {
    Section("Live Activities") {
      Picker("Show activities in", selection: $activitiesIn) {
        ForEach(ActivityPlacement.allCases) { Text($0.rawValue).tag($0.rawValue) }
      }
      .pickerStyle(.segmented)
      Text("Notch draws its own. Menu bar uses the system's Live Activity beside the notch.").font(.caption).foregroundStyle(.secondary)
      if let note = liveNote { Text(note).font(.caption).foregroundStyle(Theme.running) }
      HintedToggle(title: "Show the activity in words under the notch", hint: "A line under the resting notch; text that does not fit scrolls", isOn: $line)
        .disabled(activitiesIn == ActivityPlacement.menuBar.rawValue)
      ForEach(Self.kinds, id: \.0) { kind, title, hint in
        HintedToggle(title: title, hint: hint, isOn: Binding(
          get: { AppDefaults.shows(kind) },
          set: { AppDefaults.store.set($0, forKey: StoreKey.activity(kind)) }))
      }
    }
  }

  // Why no Live Activity shows, when one was asked for: the system starts them only for an app that lives in Applications.
  private var liveNote: String? {
    guard activitiesIn != ActivityPlacement.notch.rawValue else { return nil }
    let folder = Bundle.main.bundleURL.deletingLastPathComponent().path
    let home = NSHomeDirectory() + "/Applications"
    let installed = folder == "/Applications" || folder == home
    if !installed {
      return "This copy runs from \(folder.replacingOccurrences(of: NSHomeDirectory(), with: "~")). The system shows Live Activities only for an app in Applications, so none will appear. Open a copy placed in ~/Applications (tools/install-app.sh)."
    }
    return app.activity.live.failure.map { "The system refused a Live Activity: \($0)" }
  }
}
