import SwiftUI

// The Settings window as the Settings board draws it: a list of panes on the left, the pane on the right.
struct SettingsView: View {
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  @State private var tab: String? = "General"

  private static let panes: [(id: String, icon: String)] = [
    ("General", "gearshape"), ("Notch", "rectangle.topthird.inset.filled"), ("Notifications", "bell"), ("Inbox", "tray"), ("Git", "arrow.triangle.branch"),
    ("Accounts", "person.crop.circle"), ("Repositories", "folder"), ("Shortcuts", "command"),
  ]

  var body: some View {
    NavigationSplitView {
      List(Self.panes, id: \.id, selection: $tab) { pane in
        Label(pane.id, systemImage: pane.icon).tag(pane.id)
      }
      .navigationSplitViewColumnWidth(170)
    } detail: {
      pane.navigationTitle(tab ?? "General")
    }
    .frame(width: 760, height: 640)
    #if DEBUG
    // GITATLAS_SETTINGS_TAB=<name> opens that pane.
    .onAppear { if let name = ProcessInfo.processInfo.environment["GITATLAS_SETTINGS_TAB"] { tab = name } }
    #endif
    .preferredColorScheme((Appearance(rawValue: appearance) ?? .system).scheme)
  }

  @ViewBuilder private var pane: some View {
    switch tab ?? "General" {
    case "Notch": NotchPane()
    case "Notifications": NotificationsPane()
    case "Inbox": InboxPane()
    case "Git": GitPane()
    case "Accounts": AccountsPane()
    case "Repositories": RepositoriesPane()
    case "Shortcuts": ShortcutsPane()
    default: Form { GeneralSettingsSection() }.formStyle(.grouped)
    }
  }
}
