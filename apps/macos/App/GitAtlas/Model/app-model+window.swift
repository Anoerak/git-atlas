import AppKit

extension AppModel {
  // Brings the window forward, or opens it when it was closed. The notch and the menu bar item use this.
  func showWindow() {
    NSApp.activate()
    if let window = NSApp.windows.first(where: { $0.canBecomeMain }) {
      if window.isMiniaturized { window.deminiaturize(nil) }
      window.makeKeyAndOrderFront(nil)
    } else {
      openMainWindow?()
    }
  }
}
