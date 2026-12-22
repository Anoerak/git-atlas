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
  case .merge: "Merge"
  case .rebase: "Rebase"
  case .cherryPick: "Cherry-pick"
  case .revert: "Revert"
  }
}

private func plural(_ n: Int, _ word: String) -> String { "\(n) \(word)\(n == 1 ? "" : "s")" }

public func notificationPlan(for event: ActivityEvent) -> NotificationPlan {
  switch event {
  case let .operationStopped(repoName, repoPath, kind, files, step, total, branch):
    let place = [branch, "in \(repoName)"].compactMap { $0 }.joined(separator: " ")
    let progress = step.flatMap { s in total.map { " at step \(s) of \($0)" } } ?? ""
    return NotificationPlan(
      id: "operation:\(repoPath)", thread: repoName, title: "\(operationWord(kind)) stopped on a conflict",
      body: "\(place). \(plural(files, "file")) in conflict\(progress).", level: .timeSensitive, surface: .changes,
      open: .changes(repoPath: repoPath),
      actions: [PlanAction(id: "editor", title: "Open in VS Code", target: .editor(repoPath: repoPath)), PlanAction(id: "graph", title: "Show in graph", target: .graph(repoPath: repoPath))])
  case let .reviewRequested(pr):
    return NotificationPlan(
      id: "review:\(pr.url)", thread: shortRepo(pr.repo), title: "\(pr.author) requested your review",
      body: "\(shortRepo(pr.repo)) #\(pr.number): \(pr.title)", level: .active, surface: .pulls, open: .pull(url: pr.url),
      actions: [PlanAction(id: "open", title: "Open", target: .pull(url: pr.url)), PlanAction(id: "web", title: "Open on GitHub", target: .web(url: pr.url))])
  case let .checksFailed(pr):
    let counts = pr.checkCounts
    let total = counts.map { $0.passed + $0.failed + $0.pending }
    let how = counts.flatMap { c in total.map { "\(c.failed) of \($0) failed." } } ?? "A check failed."
    return NotificationPlan(
      id: "checks:\(pr.url)", thread: shortRepo(pr.repo), title: "Checks failed on #\(pr.number)",
      body: "\(shortRepo(pr.repo)): \(how)", level: .active, surface: .pulls, open: .pull(url: pr.url),
      actions: [PlanAction(id: "checks", title: "Open checks", target: .web(url: pr.url + "/checks"))])
  case let .merged(detail):
    return NotificationPlan(
      id: "merged:\(detail.url)", thread: shortRepo(detail.repo), title: "#\(detail.number) merged into \(detail.base)",
      body: "\(shortRepo(detail.repo)): \(detail.title)", level: .passive, surface: .pulls, open: .pull(url: detail.url), actions: [])
  case let .pushFinished(repoName, repoPath, branch, remote, commits):
    let what = commits > 0 ? "Pushed \(plural(commits, "commit"))" : "Push finished"
    let to = [branch, remote.map { "to \($0)" }].compactMap { $0 }.joined(separator: " ")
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
