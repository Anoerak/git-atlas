import AppKit
import SwiftUI

// The panes, in the order the Linux app has them.
enum SettingsPane: String, CaseIterable, Identifiable {
  case general = "General", notch = "Notch", notifications = "Notifications", git = "Git", accounts = "Accounts", inbox = "Inbox",
       repositories = "Repositories", shortcuts = "Shortcuts"

  var id: String { rawValue }

  var icon: String {
    switch self {
    case .general: "gearshape.fill"
    case .notch: "rectangle.topthird.inset.filled"
    case .notifications: "bell.badge.fill"
    case .git: "arrow.triangle.branch"
    case .accounts: "person.fill"
    case .inbox: "tray.fill"
    case .repositories: "folder.fill"
    case .shortcuts: "command"
    }
  }

  var tint: Color {
    switch self {
    case .general: .gray
    case .notch: .indigo
    case .notifications: .red
    case .git: .orange
    case .accounts: .blue
    case .inbox: .teal
    case .repositories: .cyan
    case .shortcuts: .purple
    }
  }

  // The raw value is what a launch option names the pane by, so the shown name is apart from it.
  var title: String {
    switch self {
    case .general: String(localized: "General")
    case .notch: String(localized: "Notch")
    case .notifications: String(localized: "Notifications")
    case .git: "Git"
    case .accounts: String(localized: "Accounts")
    case .inbox: String(localized: "Inbox")
    case .repositories: String(localized: "Repositories")
    case .shortcuts: String(localized: "Shortcuts")
    }
  }

  var summary: String {
    switch self {
    case .general: String(localized: "How the app looks and when it runs")
    case .notch: String(localized: "The notch and its Live Activities")
    case .notifications: String(localized: "Banners and quiet time")
    case .git: String(localized: "History, diffs, pushing and the assistant")
    case .accounts: String(localized: "GitHub sign-in and how often it is asked")
    case .inbox: String(localized: "What the inbox gathers, shows and counts")
    case .repositories: String(localized: "The repositories that are open")
    case .shortcuts: String(localized: "Keys for what the menus and the notch do")
    }
  }
}

// The Settings window, laid out as System Settings is: the panes in the system's own sidebar, which cannot be folded away, and the
// pane's name in the toolbar.
struct SettingsView: View {
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  @State private var pane = SettingsPane.general
  // The panes to go back and forward to, as the arrows of System Settings do.
  @State private var before: [SettingsPane] = []
  @State private var after: [SettingsPane] = []

  private static let groups: [[SettingsPane]] = [[.general, .notch, .notifications], [.git, .repositories], [.accounts, .inbox], [.shortcuts]]

  var body: some View {
    NavigationSplitView(columnVisibility: .constant(.all)) {
      List(selection: Binding(get: { Optional(pane) }, set: { if let next = $0 { open(next) } })) {
        ForEach(Self.groups, id: \.first) { group in
          Section {
            ForEach(group) { item in
              Label { Text(item.title) } icon: { SettingsIcon(pane: item, size: 20) }.tag(item)
            }
          }
        }
      }
      // Settings ignores the column width alone; the frame keeps the longest translated name whole.
      .frame(minWidth: 200)
      .navigationSplitViewColumnWidth(200)
      .toolbar(removing: .sidebarToggle)
    } detail: {
      content
        .navigationTitle(pane.title)
        .toolbar {
          ToolbarItem(placement: .navigation) {
            ControlGroup {
              Button("Back", systemImage: "chevron.backward") { step(from: &before, to: &after) }.disabled(before.isEmpty)
              Button("Forward", systemImage: "chevron.forward") { step(from: &after, to: &before) }.disabled(after.isEmpty)
            }
            .controlGroupStyle(.navigation)
          }
        }
    }
    .frame(width: 820)
    .frame(minHeight: 500, idealHeight: 640, maxHeight: .infinity)
    .background(OneLineToolbar())
    #if DEBUG
    // GITATLAS_SETTINGS_TAB=<name> opens that pane.
    .onAppear { if let name = ProcessInfo.processInfo.environment["GITATLAS_SETTINGS_TAB"], let asked = SettingsPane(rawValue: name) { pane = asked } }
    #endif
    .preferredColorScheme((Appearance(rawValue: appearance) ?? .system).scheme)
  }

  private func open(_ next: SettingsPane) {
    guard next != pane else { return }
    before.append(pane)
    after = []
    pane = next
  }

  private func step(from: inout [SettingsPane], to: inout [SettingsPane]) {
    guard let next = from.popLast() else { return }
    to.append(pane)
    pane = next
  }

  @ViewBuilder private var content: some View {
    switch pane {
    case .general: GeneralPane()
    case .notch: NotchPane()
    case .notifications: NotificationsPane()
    case .git: GitPane()
    case .accounts: AccountsPane()
    case .inbox: InboxPane()
    case .repositories: RepositoriesPane()
    case .shortcuts: ShortcutsPane()
    }
  }
}

// A Settings window puts its toolbar in a row under the title. This asks for the one line System Settings has, which SwiftUI's
// toolbar style does not reach here.
private struct OneLineToolbar: NSViewRepresentable {
  func makeNSView(context: Context) -> NSView { Probe() }
  func updateNSView(_ view: NSView, context: Context) { view.window?.toolbarStyle = .unified }

  private final class Probe: NSView {
    override func viewDidMoveToWindow() {
      super.viewDidMoveToWindow()
      window?.toolbarStyle = .unified
    }
  }
}

// The card at the top of a pane, as System Settings draws it: the pane's symbol, its name and what is in it.
struct SettingsHeader: View {
  let pane: SettingsPane

  var body: some View {
    Section {
      VStack(spacing: 6) {
        SettingsIcon(pane: pane, size: 52)
        Text(pane.title).font(.title2.weight(.bold))
        Text(pane.summary).font(.callout).foregroundStyle(.secondary).multilineTextAlignment(.center)
      }
      .frame(maxWidth: .infinity)
      .padding(.vertical, 8)
      .accessibilityElement(children: .combine)
    }
  }
}

// A pane's symbol on its colour.
private struct SettingsIcon: View {
  let pane: SettingsPane
  let size: CGFloat

  var body: some View {
    Image(systemName: pane.icon)
      .font(.system(size: size * 0.52, weight: .semibold))
      .foregroundStyle(.white)
      .frame(width: size, height: size)
      .background(pane.tint.gradient, in: .rect(cornerRadius: size * 0.26))
      .accessibilityHidden(true)
  }
}
