import AppKit
import GitAtlasKit
import SwiftUI

// The gitatlas:// links of the widgets and controls arrive here, not as a new window.
final class LinkDelegate: NSObject, NSApplicationDelegate {
  static var open: (URL) -> Void = { _ in }

  func application(_ application: NSApplication, open urls: [URL]) { urls.forEach { LinkDelegate.open($0) } }
}

@main
struct GitAtlasApp: App {
  @NSApplicationDelegateAdaptor(LinkDelegate.self) private var links
  @State private var app: AppModel
  @State private var notch: NotchController
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  @AppStorage(StoreKey.showMenuBarItem, store: AppDefaults.store) private var showItem = true
  @AppStorage(StoreKey.hideMenuBarItemUntilNeeded, store: AppDefaults.store) private var hideUntilNeeded = false

  // Optionally only while something needs you.
  private var itemInserted: Bool { showItem && (!hideUntilNeeded || (app.github.isSignedIn && app.github.attention.total > 0)) }

  init() {
    _ = AppLanguage.atLaunch
    let model = AppModel()
    LinkDelegate.open = { [weak model] url in model?.handle(url) }
    _app = State(initialValue: model)
    _notch = State(initialValue: NotchController(app: model))
  }

  var body: some Scene {
    WindowGroup(id: "main") {
      RootView()
        .environment(app)
        .task { notch.start() }
        #if DEBUG
        .task { await LaunchOptions.apply(app, notch: notch) }
        #endif
    }
    .defaultSize(width: 1340, height: 800)
    // Links arrive in LinkDelegate; without this SwiftUI opens a new window for every one.
    .handlesExternalEvents(matching: [])
    .commands {
      CommandGroup(replacing: .newItem) {
        Button("Open Repository…") { app.chooseRepository() }.keyboardShortcut("o")
        Button("Scan a Folder for Repositories…") { app.chooseRepositoryFolder(announce: true) }.keyboardShortcut("o", modifiers: [.command, .shift])
      }
      SidebarCommands()
      CommandGroup(replacing: .help) {
        Button("Welcome Guide") { app.showGuide = true }
        OpenWindowButton(title: String(localized: "Report a Bug…"), id: "report")
      }
      CommandGroup(replacing: .appInfo) { OpenWindowButton(title: String(localized: "About Git Atlas"), id: "about") }
      CommandMenu("Go") {
        Button("Pull Requests: Needs You") { app.place = .pulls(.needsYou) }.keyboardShortcut("1")
        Button("Inbox: Unread") { app.place = .inbox(.unread) }.keyboardShortcut("2")
        Divider()
        Button("Graph") { app.place = .git; app.section = .graph }.keyboardShortcut("3")
        Button("Changes") { app.place = .git; app.section = .changes }.keyboardShortcut("4")
        Button("Compare") { app.place = .git; app.section = .compare }.keyboardShortcut("5")
        Button("Search or Filter") { app.find() }.keyboardShortcut("f")
        Divider()
        Button("Next Repository") { app.stepRepository(1) }.keyboardShortcut("]", modifiers: [.command, .shift]).disabled(app.repos.count < 2)
        Button("Previous Repository") { app.stepRepository(-1) }.keyboardShortcut("[", modifiers: [.command, .shift]).disabled(app.repos.count < 2)
        Divider()
        Button("Refresh Pull Requests and Inbox") { Task { await app.github.refreshAll() } }.keyboardShortcut("r").disabled(!app.github.isSignedIn)
      }
      CommandMenu("Git") {
        Button("Fetch") { Task { await app.current?.fetch() } }.keyboardShortcut("f", modifiers: [.command, .option]).disabled(app.current == nil)
        Button("Pull") { Task { await app.current?.pull() } }.keyboardShortcut("l", modifiers: [.command, .option]).disabled(app.current == nil)
        Button("Push") { Task { await app.current?.push() } }.keyboardShortcut("p", modifiers: [.command, .option]).disabled(app.current == nil)
        Button("Commit Message") { app.writeCommit() }.keyboardShortcut("c", modifiers: [.command, .shift]).disabled(app.current == nil)
        Button("Write Commit Message with the Assistant") { app.writeCommit(); Task { await app.current?.writeMessage() } }
          .keyboardShortcut("m", modifiers: [.command, .shift]).disabled(app.current?.canWriteMessage != true)
        Divider()
        Button("Undo and Reflog…") { Task { await app.current?.openReflog() } }.disabled(app.current == nil)
        Button("Branch Health…") { Task { await app.current?.openHealth() } }.disabled(app.current == nil)
        Button("Lost and Found…") { Task { await app.current?.openLost() } }.keyboardShortcut("d", modifiers: [.command, .shift]).disabled(app.current == nil)
        Button("Open a Pull Request…") { Task { await app.current?.openPull(from: nil, github: app.github) } }.disabled(app.current == nil)
      }
      CommandGroup(after: .sidebar) {
        Button("Show or Hide Details") { app.toggleDetails() }.keyboardShortcut("i", modifiers: [.command, .option]).disabled(app.detailsKey == nil)
        Button("Show or Hide Diff") { Task { await app.current?.toggleDiff() } }.keyboardShortcut("j").disabled(app.place != .git || app.current?.hasDiffToToggle != true)
      }
      CommandGroup(after: .toolbar) {
        Picker("Appearance", selection: $appearance) {
          ForEach(Appearance.allCases) { Text($0.label).tag($0.rawValue) }
        }
        .pickerStyle(.inline)
      }
    }
    MenuBarExtra(isInserted: .constant(itemInserted)) {
      MenuBarContent(controller: notch).environment(app)
    } label: {
      MenuBarLabel().environment(app)
    }
    .menuBarExtraStyle(.window)
    Settings { SettingsView().environment(app) }
      .windowResizability(.contentSize)
      .defaultSize(width: 780, height: 640)
    Window("About Git Atlas", id: "about") { AboutView() }
      .windowResizability(.contentSize).defaultLaunchBehavior(.suppressed).restorationBehavior(.disabled).commandsRemoved()
      // No title bar over the icon, and the window can be moved by any part of it.
      .windowStyle(.hiddenTitleBar).windowBackgroundDragBehavior(.enabled)
    Window("Report a Bug", id: "report") { BugReportView().environment(app) }
      .defaultLaunchBehavior(.suppressed).restorationBehavior(.disabled).commandsRemoved()
  }
}
