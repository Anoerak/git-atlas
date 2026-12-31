import AppKit
import GitAtlasKit
import UserNotifications

// The five notices. The rules (text, level, what is skipped) are in the Kit; this hands them to the system and routes a tap back.
final class NotificationEngine: NSObject, UNUserNotificationCenterDelegate {
  // A tap or a button, as the place it leads to.
  var opened: ((NotificationTarget) -> Void)?
  private let center = UNUserNotificationCenter.current()
  // The request ids of what was delivered, for the debug log of what the engine did.
  private(set) var delivered: [String] = []

  func start() {
    center.delegate = self
    center.setNotificationCategories(Set(Self.categories))
    center.getNotificationSettings { [center] settings in
      if settings.authorizationStatus == .notDetermined { center.requestAuthorization(options: [.alert, .sound]) { _, _ in } }
    }
  }

  func deliver(_ plan: NotificationPlan, looking: LookingAt) {
    guard shouldPresent(plan, looking: looking) else { return }
    let content = UNMutableNotificationContent()
    content.title = plan.title
    content.body = plan.body
    content.threadIdentifier = plan.thread
    content.categoryIdentifier = Self.category(for: plan)
    content.interruptionLevel = switch plan.level {
    case .timeSensitive: .timeSensitive
    case .active: .active
    case .passive: .passive
    }
    var info: [String: String] = ["open": Self.encode(plan.open)]
    for action in plan.actions { info[action.id] = Self.encode(action.target) }
    content.userInfo = info
    delivered.append(plan.id)
    center.add(UNNotificationRequest(identifier: plan.id + ":" + UUID().uuidString, content: content, trigger: nil))
  }

  // MARK: Routing

  func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse) async {
    let key = response.actionIdentifier == UNNotificationDefaultActionIdentifier ? "open" : response.actionIdentifier
    guard let text = response.notification.request.content.userInfo[key] as? String, let target = Self.decode(text) else { return }
    await MainActor.run { opened?(target) }
  }

  func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification) async -> UNNotificationPresentationOptions {
    [.banner, .list]
  }

  // MARK: Categories and encoding

  private static let categories: [UNNotificationCategory] = [
    category("conflict", [("editor", String(localized: "Open in VS Code")), ("graph", String(localized: "Show in graph"))]),
    category("review", [("open", String(localized: "Open")), ("web", String(localized: "Open on GitHub"))]),
    category("checks", [("checks", String(localized: "Open checks"))]),
    category("plain", []),
  ]

  private static func category(_ id: String, _ actions: [(String, String)]) -> UNNotificationCategory {
    UNNotificationCategory(identifier: id, actions: actions.map { UNNotificationAction(identifier: $0.0, title: $0.1, options: [.foreground]) }, intentIdentifiers: [])
  }

  private static func category(for plan: NotificationPlan) -> String {
    switch plan.actions.first?.id {
    case "editor": "conflict"
    case "open": "review"
    case "checks": "checks"
    default: "plain"
    }
  }

  static func encode(_ target: NotificationTarget) -> String {
    switch target {
    case .changes(let path): "changes|\(path)"
    case .graph(let path): "graph|\(path)"
    case .editor(let path): "editor|\(path)"
    case .pull(let url): "pull|\(url)"
    case .web(let url): "web|\(url)"
    }
  }

  static func decode(_ text: String) -> NotificationTarget? {
    guard let bar = text.firstIndex(of: "|") else { return nil }
    let value = String(text[text.index(after: bar)...])
    switch text[..<bar] {
    case "changes": return .changes(repoPath: value)
    case "graph": return .graph(repoPath: value)
    case "editor": return .editor(repoPath: value)
    case "pull": return .pull(url: value)
    case "web": return .web(url: value)
    default: return nil
    }
  }
}
