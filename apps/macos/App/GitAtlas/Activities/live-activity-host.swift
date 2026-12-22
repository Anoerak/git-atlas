import ActivityKit
import Foundation
import GitAtlasKit
import Observation

// The system Live Activity, for "Menu bar" and "Both". ActivityKit on the Mac needs macOS 27.3; on anything older this does nothing.
@MainActor
final class LiveActivityHost {
  private var host: AnyObject?
  var failure: String? { (host as? LiveHostProbe)?.failure }
  var report: String { (host as? LiveHostProbe)?.report ?? "no host (older than macOS 27.3)" }

  func attach(_ center: ActivityCenter) {
    guard #available(macOS 27.3, *) else { return }
    let created = LiveHost(center)
    host = created
    created.start()
  }
}

@MainActor
protocol LiveHostProbe: AnyObject {
  var failure: String? { get }
  var report: String { get }
}

@available(macOS 27.3, *)
@MainActor
final class LiveHost: LiveHostProbe {
  private weak var center: ActivityCenter?
  // ActivityKit hands out non-Sendable handles and takes them back in async calls; they stay on the main actor in practice.
  nonisolated(unsafe) private var running: [String: ActivityKit.Activity<GitAtlasActivityAttributes>] = [:]
  private var shown: [String: LiveActivityState] = [:]
  private(set) var failure: String?
  var report: String { "running \(running.count) [\(running.keys.sorted().joined(separator: ", "))], system lists \(ActivityKit.Activity<GitAtlasActivityAttributes>.activities.count), failure: \(failure ?? "none")" }

  init(_ center: ActivityCenter) { self.center = center }

  func start() {
    // Live Activities outlive the process: take over the ones a previous run left, and let sync end what is no longer wanted.
    for existing in ActivityKit.Activity<GitAtlasActivityAttributes>.activities { running[existing.attributes.activityID] = existing }
    NotificationCenter.default.addObserver(forName: UserDefaults.didChangeNotification, object: nil, queue: .main) { [weak self] _ in
      Task { @MainActor in self?.watch() }
    }
    watch()
  }

  // Told before a change lands, so the next read waits a moment; that also folds a burst of changes into one update.
  private func watch() {
    let wanted = withObservationTracking { want() } onChange: { [weak self] in
      Task { @MainActor in
        try? await Task.sleep(for: .milliseconds(400))
        self?.watch()
      }
    }
    Task { await sync(wanted) }
  }

  private func want() -> [GitAtlasKit.Activity] {
    guard AppDefaults.activitiesIn != .notch, let center else { return [] }
    return Array(center.current.prefix(2))
  }

  private func sync(_ wanted: [GitAtlasKit.Activity]) async {
    let ids = Set(wanted.map(\.id))
    for (id, live) in running where !ids.contains(id) {
      await live.end(nil, dismissalPolicy: .immediate)
      running[id] = nil
      shown[id] = nil
    }
    for item in wanted {
      let state = liveState(item)
      if shown[item.id] == state { continue }
      let content = ActivityContent(state: state, staleDate: nil)
      if let live = running[item.id] {
        await live.update(content)
      } else {
        do {
          running[item.id] = try ActivityKit.Activity.request(attributes: GitAtlasActivityAttributes(activityID: item.id), content: content, pushType: nil)
          failure = nil
        } catch {
          failure = "\(error)"
          continue
        }
      }
      shown[item.id] = state
    }
  }
}
