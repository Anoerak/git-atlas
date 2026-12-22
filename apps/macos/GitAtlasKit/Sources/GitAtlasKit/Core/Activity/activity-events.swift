import Foundation

// What the notifications are made of: something happened, once.
public enum ActivityEvent: Equatable, Sendable {
  case operationStopped(repoName: String, repoPath: String, kind: OperationKind, files: Int, step: Int?, total: Int?, branch: String?)
  case reviewRequested(PullRequest)
  case checksFailed(PullRequest)
  case merged(PullRequestDetail)
  case pushFinished(repoName: String, repoPath: String?, branch: String?, remote: String?, commits: Int)
}

// Compares each load of the pull requests with the last. The first load only remembers, so a restart announces nothing old.
public struct PullTracker: Sendable {
  private var primed = false
  private var review: Set<String> = []
  private var mine: [String: PullRequest] = [:]

  public init() {}

  // `gone` are pull requests of yours that left the open list; the caller looks each one up to see if it was merged.
  public mutating func update(mine fresh: [PullRequest], review freshReview: [PullRequest]) -> (events: [ActivityEvent], gone: [PullRequest]) {
    defer {
      primed = true
      review = Set(freshReview.map(\.url))
      mine = Dictionary(fresh.map { ($0.url, $0) }, uniquingKeysWith: { $1 })
    }
    guard primed else { return ([], []) }
    var events = freshReview.filter { !review.contains($0.url) }.map { ActivityEvent.reviewRequested($0) }
    for pr in fresh {
      if let before = mine[pr.url], before.checks != .failure, pr.checks == .failure { events.append(.checksFailed(pr)) }
    }
    let now = Set(fresh.map(\.url))
    return (events, mine.values.filter { !now.contains($0.url) }.sorted { $0.url < $1.url })
  }
}

// Announces an operation once, when it stops with files in conflict; one that was already there at launch is not news.
public struct OperationTracker: Sendable {
  private var seen: [String: OperationKind?] = [:]

  public init() {}

  public mutating func update(repoName: String, repoPath: String, status: StatusData) -> ActivityEvent? {
    let before = seen[repoPath]
    seen[repoPath] = .some(status.operation)
    guard let kind = status.operation, !status.conflicted.isEmpty, let known = before, known != kind else { return nil }
    return .operationStopped(repoName: repoName, repoPath: repoPath, kind: kind, files: status.conflicted.count, step: status.rebase?.step, total: status.rebase?.total, branch: status.branch)
  }
}

// A push that was in the process list and is not any more has finished.
public struct PushTracker: Sendable {
  private var running: Set<PushProcess> = []

  public init() {}

  public mutating func update(_ now: [PushProcess]) -> [PushProcess] {
    let finished = running.filter { old in !now.contains { $0.pid == old.pid } }
    running = Set(now)
    return finished.sorted { $0.pid < $1.pid }
  }
}
