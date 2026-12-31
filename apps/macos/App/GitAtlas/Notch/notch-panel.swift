import AppKit
import GitAtlasKit
import SwiftUI

// A borderless panel above the menu bar. Non-activating: hovering or clicking it never takes the keyboard from the app in front.
final class NotchPanel: NSPanel {
  // Only while it is open (and clicked), so a text field in it can be typed into.
  var wantsKey = false

  init() {
    super.init(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
    collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
    isOpaque = false
    backgroundColor = .clear
    hasShadow = false
    acceptsMouseMovedEvents = true
    becomesKeyOnlyIfNeeded = true
    hidesOnDeactivate = false
    isReleasedWhenClosed = false
    // The notch is black, so its content is always drawn for the dark appearance.
    appearance = NSAppearance(named: .darkAqua)
  }

  // Called for every click, left or right, on the panel, before the content gets it, so the controller can pin the panel and the buttons still work.
  var clicked: (() -> Void)?

  // Esc closes it, wherever the focus is in it.
  var cancelled: (() -> Void)?

  // A key pressed outside a text box; true when the notch used it.
  var typed: ((NotchKey) -> Bool)?

  override func sendEvent(_ event: NSEvent) {
    if event.type == .leftMouseDown || event.type == .rightMouseDown { clicked?() }
    if event.type == .keyDown, event.keyCode == 53 { cancelled?(); return }
    if event.type == .keyDown, event.modifierFlags.isDisjoint(with: [.command, .control, .option]), !(firstResponder is NSText),
       let key = notchKey(event.characters ?? "", keyCode: event.keyCode), typed?(key) == true { return }
    super.sendEvent(event)
  }

  override var canBecomeKey: Bool { wantsKey }
  override var canBecomeMain: Bool { false }
}

// Reports the pointer. A tracking area on the panel's content, as measured in spike 0: enter, exit and click arrive over the notch.
final class NotchContainer: NSView {
  var entered: (() -> Void)?
  var exited: (() -> Void)?

  override func updateTrackingAreas() {
    trackingAreas.forEach(removeTrackingArea)
    addTrackingArea(NSTrackingArea(rect: bounds, options: [.activeAlways, .mouseEnteredAndExited, .inVisibleRect], owner: self))
  }

  override func mouseEntered(with event: NSEvent) { entered?() }
  override func mouseExited(with event: NSEvent) { exited?() }
  override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

// The SwiftUI content takes the first click even when the panel is not key.
final class NotchHostingView<Content: View>: NSHostingView<Content> {
  override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}
