import ServiceManagement
import SwiftUI

// How the app looks and whether it starts with the Mac.
struct GeneralSettingsSection: View {
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue
  @AppStorage(StoreKey.gravatar, store: AppDefaults.store) private var gravatar = true
  @AppStorage(StoreKey.showMenuBarItem, store: AppDefaults.store) private var showItem = true
  @AppStorage(StoreKey.hideMenuBarItemUntilNeeded, store: AppDefaults.store) private var hideUntilNeeded = false
  @State private var atLogin = SMAppService.mainApp.status == .enabled
  @State private var problem: String?

  var body: some View {
    Section("General") {
      Picker("Appearance", selection: $appearance) {
        ForEach(Appearance.allCases) { Text($0.label).tag($0.rawValue) }
      }
      .pickerStyle(.segmented)
      Toggle("Show Git Atlas in the menu bar", isOn: $showItem)
      Toggle("Hide it until something needs me", isOn: $hideUntilNeeded).disabled(!showItem)
      Toggle("Gravatar pictures", isOn: $gravatar)
        .help("Looks up each commit author's picture on Gravatar, using a hash of their email. Initials when off.")
      Toggle("Open Git Atlas at login", isOn: Binding(get: { atLogin }, set: setLogin))
      if SMAppService.mainApp.status == .requiresApproval {
        Text("Allow Git Atlas under System Settings, General, Login Items.").font(.caption).foregroundStyle(Theme.running)
      }
      if let problem { Text(problem).font(.caption).foregroundStyle(Theme.failing) }
    }
  }

  private func setLogin(_ on: Bool) {
    do {
      if on { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
      problem = nil
    } catch {
      problem = "The system refused: \(error.localizedDescription)"
    }
    atLogin = SMAppService.mainApp.status == .enabled
  }
}
