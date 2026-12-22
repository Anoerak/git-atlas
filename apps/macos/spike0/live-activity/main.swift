// Spike 0, item 2: what lets a Mac app start a Live Activity, and can it update and end one from the background?
// Run (after installing the bundle in ~/Applications, see build.sh): open -W -a ~/Applications/Spike0.app --args <policy> <surface> <seconds>
//   policy:  regular | accessory      surface: none | window | panel
// It requests an activity once the surface is up, hides the surface after 4 s, updates at 7 s, ends at 11 s.
import AppKit
import ActivityKit

setvbuf(stdout, nil, _IOLBF, 0)
let args = CommandLine.arguments
let policy = args.count > 1 ? args[1] : "accessory"
let surface = args.count > 2 ? args[2] : "none"
let seconds = Double(args.count > 3 ? args[3] : "14") ?? 14
let t0 = Date()
func log(_ s: String) { print(String(format: "%5.1f", Date().timeIntervalSince(t0)), s) }

if policy == "cleanup" {
  // Lists the activities the system still holds for this app and ends them (they outlive the process).
  Task {
    for a in Activity<SpikeAttributes>.activities { log("found \(a.id) \(a.activityState)"); await a.end(nil, dismissalPolicy: .immediate); log("ended \(a.id)") }
    log("left: \(Activity<SpikeAttributes>.activities.count)"); exit(0)
  }
  RunLoop.main.run()
}
_ = NSApplication.shared
NSApplication.shared.setActivationPolicy(policy == "regular" ? .regular : .accessory)

var shown: NSWindow?
switch surface {
case "window":
  let w = NSWindow(contentRect: NSRect(x: 200, y: 200, width: 360, height: 100), styleMask: [.titled, .closable], backing: .buffered, defer: false)
  w.title = "Spike 0"; w.contentView = NSTextField(labelWithString: "Live Activity spike"); w.makeKeyAndOrderFront(nil); shown = w
case "panel":
  guard let s = NSScreen.main else { exit(1) }
  let p = NSPanel(contentRect: NSRect(x: s.frame.midX - 110, y: s.frame.maxY - 38, width: 220, height: 38), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
  p.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
  p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
  p.isOpaque = false; p.backgroundColor = NSColor(white: 0, alpha: 0.9); p.orderFrontRegardless(); shown = p
default: break
}
log("policy \(policy) surface \(surface) enabled \(ActivityAuthorizationInfo().areActivitiesEnabled)")

func state(_ done: Int) -> SpikeAttributes.ContentState { .init(label: "checks running", done: done, total: 5) }
var activity: Activity<SpikeAttributes>?

DispatchQueue.main.asyncAfter(deadline: .now() + 1.0) {
  Task { @MainActor in
    do {
      activity = try Activity.request(attributes: SpikeAttributes(repo: "harbor-api"), content: ActivityContent(state: state(2), staleDate: nil), pushType: nil)
      log("requested ok \(activity!.id)")
    } catch {
      log("request failed: \(error)")
      if let e = error as? ActivityAuthorizationError { log("  reason: \(e.failureReason ?? "-")") }
    }
  }
}
DispatchQueue.main.asyncAfter(deadline: .now() + 4.0) { shown?.orderOut(nil); log("surface hidden, app is background now") }
DispatchQueue.main.asyncAfter(deadline: .now() + 7.0) {
  Task { await activity?.update(ActivityContent(state: state(3), staleDate: nil)); log("update sent (3/5)") }
}
DispatchQueue.main.asyncAfter(deadline: .now() + 11.0) {
  Task { await activity?.end(nil, dismissalPolicy: .immediate); log("end sent") }
}
DispatchQueue.main.asyncAfter(deadline: .now() + seconds) { exit(0) }
NSApplication.shared.run()
