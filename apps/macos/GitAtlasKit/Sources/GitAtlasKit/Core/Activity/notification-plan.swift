import Foundation

public enum NotificationLevel: String, Sendable { case timeSensitive, active, passive }

// Which view of the app would already show an event.
public enum EventSurface: String, Sendable { case graph, changes, pulls, inbox }

// Where a tap or a button goes. Open actions only: never abort a rebase or merge a pull request from a banner.
public enum NotificationTarget: Equatable, Sendable {
  case changes(repoPath: String)
  case graph(repoPath: String)
  case editor(repoPath: String)
  case pull(url: String)
  case web(url: String)
}

public struct PlanAction: Equatable, Sendable {
  public var id: String
  public var title: String
  public var target: NotificationTarget
}

public struct NotificationPlan: Equatable, Sendable {
  public var id: String
  // One stack per repository in Notification Centre.
  public var thread: String
  public var title: String
  public var body: String
  public var level: NotificationLevel
  public var surface: EventSurface
  public var open: NotificationTarget
  public var actions: [PlanAction]
}

private func operationWord(_ kind: OperationKind) -> String {
  switch kind {
  case .merge: String(localized: "Merge", bundle: .module)
  case .rebase: String(localized: "Rebase", bundle: .module)
  case .cherryPick: String(localized: "Cherry-pick", bundle: .module)
  case .revert: String(localized: "Revert", bundle: .module)
  }
}


public func notificationPlan(for event: ActivityEvent) -> NotificationPlan {
  switch event {
  case let .operationStopped(repoName, repoPath, kind, files, step, total, branch):
    let place = [branch, String(localized: "in \(repoName)", bundle: .module)].compactMap { $0 }.joined(separator: " ")
    let progress = step.flatMap { s in total.map { String(localized: "at step \(s) of \($0)", bundle: .module) } } ?? ""
    return NotificationPlan(
      id: "operation:\(repoPath)", thread: repoName, title: String(localized: "\(operationWord(kind)) stopped on a conflict", bundle: .module),
      body: "\(place). \(String(localized: "\(files) files in conflict", bundle: .module))\(progress.isEmpty ? "" : " \(progress)").", level: .timeSensitive, surface: .changes,
      open: .changes(repoPath: repoPath),
      actions: [PlanAction(id: "editor", title: String(localized: "Open in VS Code", bundle: .module), target: .editor(repoPath: repoPath)), PlanAction(id: "graph", title: String(localized: "Show in graph", bundle: .module), target: .graph(repoPath: repoPath))])
  case let .reviewRequested(pr):
    return NotificationPlan(
      id: "review:\(pr.url)", thread: shortRepo(pr.repo), title: String(localized: "\(pr.author) requested your review", bundle: .module),
      body: "\(shortRepo(pr.repo)) #\(pr.number): \(pr.title)", level: .active, surface: .pulls, open: .pull(url: pr.url),
      actions: [PlanAction(id: "open", title: String(localized: "Open", bundle: .module), target: .pull(url: pr.url)), PlanAction(id: "web", title: String(localized: "Open on GitHub", bundle: .module), target: .web(url: pr.url))])
  case let .checksFailed(pr):
    let counts = pr.checkCounts
    let total = counts.map { $0.passed + $0.failed + $0.pending }
    let how = counts.flatMap { c in total.map { String(localized: "\(c.failed) of \($0) failed.", bundle: .module) } } ?? String(localized: "A check failed.", bundle: .module)
    return NotificationPlan(
      id: "checks:\(pr.url)", thread: shortRepo(pr.repo), title: String(localized: "Checks failed on #\(String(pr.number))", bundle: .module),
      body: "\(shortRepo(pr.repo)): \(how)", level: .active, surface: .pulls, open: .pull(url: pr.url),
      actions: [PlanAction(id: "checks", title: String(localized: "Open checks", bundle: .module), target: .web(url: pr.url + "/checks"))])
  case let .merged(detail):
    return NotificationPlan(
      id: "merged:\(detail.url)", thread: shortRepo(detail.repo), title: String(localized: "#\(String(detail.number)) merged into \(detail.base)", bundle: .module),
      body: "\(shortRepo(detail.repo)): \(detail.title)", level: .passive, surface: .pulls, open: .pull(url: detail.url), actions: [])
  case let .pushFinished(repoName, repoPath, branch, remote, commits):
    let what = commits > 0 ? String(localized: "Pushed \(commits) commits", bundle: .module) : String(localized: "Push finished", bundle: .module)
    let to = [branch, remote.map { String(localized: "to \($0)", bundle: .module) }].compactMap { $0 }.joined(separator: " ")
    return NotificationPlan(
      id: "push:\(repoPath ?? repoName)", thread: repoName, title: what, body: to, level: .passive, surface: .graph,
      open: repoPath.map { .graph(repoPath: $0) } ?? .web(url: ""), actions: [])
  }
}

// What the person is looking at when an event arrives.
public struct LookingAt: Equatable, Sendable {
  public var windowFront: Bool
  public var notchOpen: Bool
  public var notchSurface: EventSurface?

  public init(windowFront: Bool, notchOpen: Bool, notchSurface: EventSurface?) {
    self.windowFront = windowFront
    self.notchOpen = notchOpen
    self.notchSurface = notchSurface
  }
}

// Skipped when the app window is in front, or the notch is open on the view that shows the event.
public func shouldPresent(_ plan: NotificationPlan, looking: LookingAt) -> Bool {
  if looking.windowFront { return false }
  if looking.notchOpen && looking.notchSurface == plan.surface { return false }
  return true
}
