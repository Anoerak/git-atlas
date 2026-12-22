// Spike 0, item 3: does a panel over the notch get pointer enter, exit, move and click events?
// Also: does a global mouse monitor see moves over other windows without the Accessibility permission?
// Run: bundle-pointer.sh builds PointerSpike.app; open -a PointerSpike.app --args <seconds> <accessory|regular> <main|notch>.
// Every line also goes to pointer-panel.log in the user temp folder (path printed first), for runs without a terminal.
import AppKit

setvbuf(stdout, nil, _IOLBF, 0)
let start = Date()
let logURL = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent("pointer-panel.log")
FileManager.default.createFile(atPath: logURL.path, contents: nil)
func log(_ s: String) {
  let line = String(format: "%6.2f", Date().timeIntervalSince(start)) + " " + s
  print(line)
  if let h = try? FileHandle(forWritingTo: logURL) { h.seekToEndOfFile(); h.write((line + "\n").data(using: .utf8)!); try? h.close() }
}

final class Catcher: NSView {
  override func updateTrackingAreas() {
    trackingAreas.forEach(removeTrackingArea)
    addTrackingArea(NSTrackingArea(rect: bounds, options: [.activeAlways, .mouseEnteredAndExited, .mouseMoved, .inVisibleRect], owner: self))
  }
  override func mouseEntered(with e: NSEvent) { log("panel enter \(e.locationInWindow)") }
  override func mouseExited(with e: NSEvent) { log("panel exit \(e.locationInWindow)") }
  override func mouseMoved(with e: NSEvent) { log("panel move \(e.locationInWindow)") }
  override func mouseDown(with e: NSEvent) { log("panel click \(e.locationInWindow) frontmost=\(NSWorkspace.shared.frontmostApplication?.localizedName ?? "?")") }
  override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
}

let app = NSApplication.shared
// Second argument "regular": a Dock icon, so a UI driver that only lists regular apps can grant it.
app.setActivationPolicy(CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "regular" ? .regular : .accessory)
// The panel goes on the main display: over the hardware notch if it has one, else an artificial 220 pt notch at the top
// centre. It is placed again whenever the display set changes, and every change is logged.
let p = NSPanel(contentRect: .zero, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
p.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
p.isOpaque = false; p.backgroundColor = .clear; p.hasShadow = false
p.acceptsMouseMovedEvents = true
let v = Catcher(frame: .zero); v.wantsLayer = true
v.layer?.backgroundColor = NSColor(red: 0.30, green: 0.64, blue: 1.0, alpha: 0.9).cgColor
p.contentView = v

func describeScreens() -> String {
  NSScreen.screens.enumerated().map { i, s in "#\(i)\(s == NSScreen.main ? " main" : "") \(Int(s.frame.width))x\(Int(s.frame.height)) at (\(Int(s.frame.minX)),\(Int(s.frame.minY))) top inset \(s.safeAreaInsets.top)" }.joined(separator: "; ")
}
func place(_ why: String) {
  log("\(why): screens \(NSScreen.screens.count): \(describeScreens())")
  // Placement rule: the main display (the one with the menu bar), real notch if it has one, else an artificial one.
  // Third argument "notch" picks the display that has a hardware notch instead, to test it while another display is main.
  let onNotchScreen = CommandLine.arguments.count > 3 && CommandLine.arguments[3] == "notch"
  guard let s = (onNotchScreen ? NSScreen.screens.first(where: { $0.safeAreaInsets.top > 0 }) : nil) ?? NSScreen.screens.first else { log("no screen, panel hidden"); p.orderOut(nil); return }
  let real = s.safeAreaInsets.top > 0
  let menuBar = s.frame.maxY - s.visibleFrame.maxY
  let notchW = real ? s.frame.width - (s.auxiliaryTopLeftArea?.width ?? 0) - (s.auxiliaryTopRightArea?.width ?? 0) : 220
  let h = real ? s.safeAreaInsets.top : (menuBar > 0 ? menuBar : 32)
  let w = notchW + 120
  let rect = NSRect(x: s.frame.midX - w / 2, y: s.frame.maxY - h, width: w, height: h)
  p.setFrame(rect, display: true); v.frame = NSRect(origin: .zero, size: rect.size)
  p.orderFrontRegardless()
  log("panel frame \(rect) on display #\(NSScreen.screens.firstIndex(of: s) ?? -1), hardware notch: \(real), notch \(notchW) x \(h), menu bar \(menuBar), panel visible: \(p.isVisible)")
}
place("start")
NotificationCenter.default.addObserver(forName: NSApplication.didChangeScreenParametersNotification, object: nil, queue: .main) { _ in place("display change") }
log("AX trusted: \(AXIsProcessTrusted())")

// Panel state under Mission Control, Stage Manager and Spaces: logged when it changes (checked every 0.5 s), no pointer data.
var lastState = ""
func panelState(_ why: String) {
  let st = "panel visible: \(p.isVisible), not occluded: \(p.occlusionState.contains(.visible)), on active space: \(p.isOnActiveSpace)"
  if st != lastState { lastState = st; log("\(why): \(st)") }
}
panelState("initial")
Timer.scheduledTimer(withTimeInterval: 0.5, repeats: true) { _ in panelState("state change") }
NSWorkspace.shared.notificationCenter.addObserver(forName: NSWorkspace.activeSpaceDidChangeNotification, object: nil, queue: .main) { _ in log("active space changed") }
func screenIndex(_ pt: NSPoint) -> String { NSScreen.screens.firstIndex(where: { NSMouseInRect(pt, $0.frame, false) }).map { "display #\($0)" } ?? "no display" }

var globalMoves = 0
NSEvent.addGlobalMonitorForEvents(matching: [.mouseMoved]) { e in
  globalMoves += 1
  if globalMoves % 200 == 1 { log("global moves so far: \(globalMoves), pointer on \(screenIndex(NSEvent.mouseLocation))") }
}
NSEvent.addGlobalMonitorForEvents(matching: [.leftMouseDown]) { _ in log("global click on \(screenIndex(NSEvent.mouseLocation))") }

let secs = Double(CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "90") ?? 90
DispatchQueue.main.asyncAfter(deadline: .now() + secs) { log("done, global moves seen: \(globalMoves)"); exit(0) }
app.run()
