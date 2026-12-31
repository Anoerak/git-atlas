import AppKit

extension AppModel {
  // Brings this window forward, or opens it again when it was closed. The notch and the menu bar item use this.
  func showWindow() {
    NSApp.activate()
    if let window {
      if window.isMiniaturized { window.deminiaturize(nil) }
      window.makeKeyAndOrderFront(nil)
    } else {
      hub.openWindow?(id)
    }
  }
}
