import SwiftUI

// The Settings window, one pane for each part of the Settings board.
struct SettingsView: View {
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  @State private var tab = "General"

  var body: some View {
    TabView(selection: $tab) {
      Tab("General", systemImage: "gearshape", value: "General") { Form { GeneralSettingsSection() }.formStyle(.grouped) }
      Tab("Notch", systemImage: "rectangle.topthird.inset.filled", value: "Notch") { NotchPane() }
      Tab("Notifications", systemImage: "bell", value: "Notifications") { NotificationsPane() }
      Tab("Git", systemImage: "arrow.triangle.branch", value: "Git") { GitPane() }
      Tab("Accounts", systemImage: "person.crop.circle", value: "Accounts") { AccountsPane() }
      Tab("Repositories", systemImage: "folder", value: "Repositories") { RepositoriesPane() }
      Tab("Shortcuts", systemImage: "command", value: "Shortcuts") { ShortcutsPane() }
    }
    .frame(width: 560, height: 600)
    #if DEBUG
    // GITATLAS_SETTINGS_TAB=<name> opens that pane.
    .onAppear { if let name = ProcessInfo.processInfo.environment["GITATLAS_SETTINGS_TAB"] { tab = name } }
    #endif
    .preferredColorScheme((Appearance(rawValue: appearance) ?? .system).scheme)
  }
}
