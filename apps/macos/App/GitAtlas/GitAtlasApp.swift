import AppKit
import GitAtlasKit
import SwiftUI

// The gitatlas:// links of the widgets and controls arrive here, not as a new window.
final class LinkDelegate: NSObject, NSApplicationDelegate {
  static var open: (URL) -> Void = { _ in }
  static var quitting: () -> Void = {}

  func applicationDidFinishLaunching(_ notification: Notification) { AppIcon.apply() }

  func application(_ application: NSApplication, open urls: [URL]) { urls.forEach { LinkDelegate.open($0) } }

  // Windows that close because the app quits are opened again at the next start.
  func applicationShouldTerminate(_ sender: NSApplication) -> NSApplication.TerminateReply {
    LinkDelegate.quitting()
    return .terminateNow
  }
}

@main
struct GitAtlasApp: App {
  @NSApplicationDelegateAdaptor(LinkDelegate.self) private var links
  @State private var hub: AppHub
  @State private var notch: NotchController
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue
  @AppStorage(StoreKey.look, store: AppDefaults.store) private var look = Look.standard.rawValue

  @AppStorage(StoreKey.showMenuBarItem, store: AppDefaults.store) private var showItem = true
  @AppStorage(StoreKey.hideMenuBarItemUntilNeeded, store: AppDefaults.store) private var hideUntilNeeded = false

  // The window the menus act on.
  private var app: AppModel { hub.front }

  // Optionally only while something needs you.
  private var itemInserted: Bool { showItem && (!hideUntilNeeded || (app.github.isSignedIn && app.github.attention.total > 0)) }

  init() {
    // The app reopens its own windows. With state of its own saved for them too, macOS can start the app with no window at all
    // after a Quit.
    UserDefaults.standard.register(defaults: ["ApplePersistenceIgnoreState": true])
    _ = AppLanguage.atLaunch
    let hub = AppHub()
    LinkDelegate.open = { [weak hub] url in hub?.front.handle(url) }
    LinkDelegate.quitting = { [weak hub] in hub?.quitting = true }
    _hub = State(initialValue: hub)
    _notch = State(initialValue: NotchController(hub: hub))
  }

  var body: some Scene {
    WindowGroup(id: "main", for: UUID.self) { $id in
      WindowRoot(hub: hub, id: id, notch: notch)
    } defaultValue: {
      hub.unshown
    }
    .defaultSize(width: 1340, height: 800)
    // Links arrive in LinkDelegate; without this SwiftUI opens a new window for every one.
    .handlesExternalEvents(matching: [])
    .commands {
      CommandGroup(replacing: .newItem) {
        Button("New Window") { hub.newWindow() }.keyboardShortcut("n")
        Button("Open Repository…") { app.chooseRepository() }.keyboardShortcut("o")
        Button("Scan a Folder for Repositories…") { app.chooseRepositoryFolder(announce: true) }.keyboardShortcut("o", modifiers: [.command, .shift])
      }
      SidebarCommands()
      CommandGroup(replacing: .help) {
        Button("Welcome Guide") { app.showGuide = true }
        OpenWindowButton(title: String(localized: "Report a Bug…"), id: "report")
      }
      CommandGroup(replacing: .appInfo) { OpenWindowButton(title: String(localized: "About Git Atlas"), id: "about") }
      CommandGroup(after: .appInfo) { Button("Check for Updates…") { hub.checkForUpdates() } }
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
        Button("Find Secrets…") { app.current?.openSecretSearch() }.disabled(app.current == nil)
        Button("Remove a File from History…") { app.current?.openRemoval() }.disabled(app.current == nil)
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
        // A look brings its own light or dark.
        .disabled(look != Look.standard.rawValue)
        Picker("Look", selection: $look) {
          ForEach(Look.allCases) { Text($0.label).tag($0.rawValue) }
        }
      }
    }
    MenuBarExtra(isInserted: .constant(itemInserted)) {
      FrontWindow(hub: hub) { MenuBarContent(controller: notch) }
    } label: {
      FrontWindow(hub: hub) { MenuBarLabel() }
    }
    .menuBarExtraStyle(.window)
    Settings { FrontWindow(hub: hub) { SettingsView() } }
      .windowResizability(.contentSize)
      .defaultSize(width: 780, height: 640)
    Window("About Git Atlas", id: "about") { AboutView() }
      .windowResizability(.contentSize).defaultLaunchBehavior(.suppressed).restorationBehavior(.disabled).commandsRemoved()
      // No title bar over the icon, and the window can be moved by any part of it.
      .windowStyle(.hiddenTitleBar).windowBackgroundDragBehavior(.enabled)
    Window("Report a Bug", id: "report") { FrontWindow(hub: hub) { BugReportView().lookBackground().modifier(WindowLook()) } }
      .defaultLaunchBehavior(.suppressed).restorationBehavior(.disabled).commandsRemoved()
  }
}
