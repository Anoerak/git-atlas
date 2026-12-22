// Spike 0, signing: prints what the signed build actually carries and what it can do with it.
// Run: open -W -a <built app> --stdout <file>. It shows a panel, requests a Live Activity and ends it, then exits.
import AppKit
import ActivityKit
import Security

setvbuf(stdout, nil, _IOLBF, 0)
func log(_ s: String) { print(s) }
_ = NSApplication.shared
NSApplication.shared.setActivationPolicy(.accessory)

func entitlement(_ key: String) -> String {
  guard let task = SecTaskCreateFromSelf(nil), let v = SecTaskCopyValueForEntitlement(task, key as CFString, nil) else { return "none" }
  return String(describing: v).replacingOccurrences(of: "\n", with: " ")
}
let prefix = (Bundle.main.object(forInfoDictionaryKey: "SpikeTeamPrefix") as? String) ?? ""
log("team prefix present: \(!prefix.isEmpty)")
for key in ["com.apple.security.application-groups", "com.apple.developer.usernotifications.time-sensitive", "com.apple.security.app-sandbox", "com.apple.developer.team-identifier"] {
  log("entitlement \(key == "com.apple.developer.team-identifier" ? "team-identifier (value hidden)" : key): \(key == "com.apple.developer.team-identifier" ? "present" : entitlement(key))")
}
for group in ["group.dev.gitatlas.spike0.signing", prefix + "dev.gitatlas.spike0.signing"] {
  let url = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group)
  log("group container for \(group.hasPrefix("group.") ? "group.* id" : "team prefix id"): \(url == nil ? "none" : "ok")")
  if let url { let f = url.appendingPathComponent("probe.txt"); try? "app\(Int(Date().timeIntervalSince1970) % 10000)".write(to: f, atomically: true, encoding: .utf8); log("  write and read back: \((try? String(contentsOf: f, encoding: .utf8)) ?? "failed")") }
}

guard let s = NSScreen.main else { exit(1) }
let p = NSPanel(contentRect: NSRect(x: s.frame.midX - 110, y: s.frame.maxY - 38, width: 220, height: 38), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
p.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue + 3)
p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
p.backgroundColor = NSColor(white: 0, alpha: 0.9); p.orderFrontRegardless()

DispatchQueue.main.asyncAfter(deadline: .now() + 1) {
  Task { @MainActor in
    for a in Activity<SpikeAttributes>.activities { await a.end(nil, dismissalPolicy: .immediate) }
    do {
      let a = try Activity.request(attributes: SpikeAttributes(repo: "harbor-api"), content: ActivityContent(state: .init(label: "checks running", done: 2, total: 5), staleDate: nil), pushType: nil)
      log("live activity: requested ok")
      try? await Task.sleep(nanoseconds: 12_000_000_000)
      await a.end(nil, dismissalPolicy: .immediate)
    } catch { log("live activity: failed \(error)") }
    exit(0)
  }
}
NSApplication.shared.run()
