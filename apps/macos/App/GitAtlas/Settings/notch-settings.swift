import SwiftUI

struct NotchPane: View {
  @AppStorage(StoreKey.notchMode, store: AppDefaults.store) private var mode = NotchDisplayMode.draw.rawValue
  @AppStorage(StoreKey.notchOpenOn, store: AppDefaults.store) private var openOn = NotchOpenMode.hover.rawValue
  @AppStorage(StoreKey.notchHoverDelay, store: AppDefaults.store) private var delay = 300

  var body: some View {
    Form {
      Section("The notch") {
        LabeledContent("Display") { Text("Main display").foregroundStyle(.secondary) }
        Picker("If the main display has no notch", selection: $mode) {
          ForEach(NotchDisplayMode.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.segmented)
        Picker("Open", selection: $openOn) {
          ForEach(NotchOpenMode.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.segmented)
        LabeledContent("Hover delay") {
          HStack {
            Slider(value: Binding(get: { Double(delay) }, set: { delay = Int($0) }), in: 100...1000, step: 50).frame(width: 160)
            Text("\(delay) ms").monospacedDigit().foregroundStyle(.secondary).frame(width: 60, alignment: .trailing)
          }
        }
        .disabled(openOn != NotchOpenMode.hover.rawValue)
      }
    }
    .formStyle(.grouped)
  }
}

struct NotificationsPane: View {
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.activitiesIn, store: AppDefaults.store) private var activitiesIn = ActivityPlacement.notch.rawValue
  @AppStorage(StoreKey.notificationsOn, store: AppDefaults.store) private var notificationsOn = true

  var body: some View {
    Form {
      Section("Activities and notifications") {
        Picker("Show activities in", selection: $activitiesIn) {
          ForEach(ActivityPlacement.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.segmented)
        Text("Notch draws its own. Menu bar uses the system's Live Activity beside the notch.").font(.caption).foregroundStyle(.secondary)
        if let note = liveNote { Text(note).font(.caption).foregroundStyle(Theme.running) }
        Toggle("Send notifications", isOn: $notificationsOn)
      }
    }
    .formStyle(.grouped)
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
