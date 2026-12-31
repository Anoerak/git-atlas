import AppKit
import SwiftUI

// The gear in the notch header: Settings, and the options that are changed most often, without opening the window.
struct NotchOptionsMenu: View {
  let controller: NotchController
  @Environment(AppModel.self) private var app
  @AppStorage(StoreKey.activitiesIn, store: AppDefaults.store) private var activitiesIn = ActivityPlacement.notch.rawValue
  @AppStorage(StoreKey.notificationsOn, store: AppDefaults.store) private var notificationsOn = true
  @AppStorage(StoreKey.gravatar, store: AppDefaults.store) private var gravatar = true

  var body: some View {
    Menu {
      Button("Settings…") { controller.openSettings() }
      Divider()
      Menu("Show activities in") {
        Picker("Show activities in", selection: $activitiesIn) {
          ForEach(ActivityPlacement.allCases) { Text($0.rawValue).tag($0.rawValue) }
        }
        .pickerStyle(.inline)
      }
      Toggle("Send notifications", isOn: $notificationsOn)
      QuietToggle()
      Toggle("Gravatar pictures", isOn: $gravatar)
      Divider()
      Button("Open Repository…") { controller.close(); app.chooseRepository() }
      Button("Quit Git Atlas") { NSApp.terminate(nil) }
    } label: {
      Image(systemName: "gearshape").font(.system(size: 11, weight: .semibold)).frame(width: 14, height: 12)
    }
    .menuStyle(.button).menuIndicator(.hidden).buttonStyle(.glass).controlSize(.small)
    .help("Settings and options")
    .accessibilityLabel("Settings and options")
  }
}
