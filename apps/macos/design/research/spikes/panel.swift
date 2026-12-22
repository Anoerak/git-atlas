// Spike: a borderless, non-activating panel over the notch, one level above the menu bar.
// Run: swiftc panel.swift -o panel && ./panel out.png   (prints the window server layers, saves a screenshot)
import AppKit
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
guard let s = NSScreen.screens.first(where: { $0.safeAreaInsets.top > 0 }) ?? NSScreen.main else { exit(1) }
let notchW = s.frame.width - (s.auxiliaryTopLeftArea?.width ?? 0) - (s.auxiliaryTopRightArea?.width ?? 0)
let h = s.safeAreaInsets.top
let w: CGFloat = notchW + 120
let rect = NSRect(x: s.frame.midX - w/2, y: s.frame.maxY - h, width: w, height: h)
let p = NSPanel(contentRect: rect, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
p.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
p.isOpaque = false; p.backgroundColor = .clear; p.hasShadow = false
let v = NSView(frame: NSRect(origin: .zero, size: rect.size)); v.wantsLayer = true
v.layer?.backgroundColor = NSColor(red: 0.30, green: 0.64, blue: 1.0, alpha: 0.9).cgColor
p.contentView = v
p.orderFrontRegardless()
DispatchQueue.main.asyncAfter(deadline: .now() + 1.0) {
  let info = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
  let mine = info.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == ProcessInfo.processInfo.processIdentifier }
  for w in mine { print("my window layer", w[kCGWindowLayer as String] ?? "?", "bounds", w[kCGWindowBounds as String] ?? "?") }
  let menubar = info.filter { ($0[kCGWindowOwnerName as String] as? String) == "Window Server" || ($0[kCGWindowName as String] as? String) == "Menubar" }
  for w in menubar.prefix(3) { print("system", w[kCGWindowOwnerName as String] ?? "", w[kCGWindowName as String] ?? "", "layer", w[kCGWindowLayer as String] ?? "?", w[kCGWindowBounds as String] ?? "?") }
  print("notch width", notchW, "height", h, "level", p.level.rawValue, "mainMenu", NSWindow.Level.mainMenu.rawValue)
  let t = Process(); t.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture"); t.arguments = ["-x","-R","\(Int(s.frame.midX-300)),0,600,60",(CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "/tmp/notch.png")]; try? t.run(); t.waitUntilExit()
  exit(0)
}
app.run()
