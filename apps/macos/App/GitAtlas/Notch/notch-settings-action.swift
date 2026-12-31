import AppKit

// The app menu's own Settings item runs, as the shortcut does. The `showSettingsWindow:` selector reaches the app's delegate but opens
// nothing in this SwiftUI version.
func openSettingsWindow() {
  NSApp.activate()
  let menu = NSApp.mainMenu?.items.first?.submenu
  if let index = menu?.items.firstIndex(where: { $0.keyEquivalent == "," && $0.keyEquivalentModifierMask == .command }) {
    menu?.performActionForItem(at: index)
  } else {
    NSApp.sendAction(Selector(("showSettingsWindow:")), to: nil, from: nil)
  }
}

extension NotchController {
  // The gear menu's Settings entry: the panel gives way first.
  func openSettings() {
    close()
    openSettingsWindow()
  }
}
