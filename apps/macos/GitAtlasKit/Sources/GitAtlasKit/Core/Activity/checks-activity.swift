import Foundation

// Checks that are still running on a pull request of yours. `detail` has the per check rows when they were fetched.
public func checksActivity(_ pr: PullRequest, detail: PullRequestDetail?) -> Activity? {
  guard pr.checks == .pending else { return nil }
  let rows = detail?.checks ?? []
  let counts = pr.checkCounts
  let finished = counts.map { $0.passed + $0.failed }
  let total = counts.map { $0.passed + $0.failed + $0.pending }
  let failed = (counts?.failed ?? 0) > 0
  return Activity(
    id: "checks:\(pr.url)", kind: .checks, repoName: shortRepo(pr.repo), repoPath: nil,
    title: failed ? String(localized: "Checks failing", bundle: .module) : String(localized: "Checks running", bundle: .module), subtitle: "#\(pr.number) \(pr.title)", symbol: "circle.dotted",
    count: finished.flatMap { done in total.map { "\(done)/\($0)" } }, tint: failed ? .alert : .running, urgency: failed ? 70 : 60, lasts: nil,
    body: .checks(ChecksBody(number: pr.number, title: pr.title, repo: pr.repo, url: pr.url, checks: rows, counts: counts)))
}

func shortRepo(_ repo: String) -> String { repo.split(separator: "/").last.map(String.init) ?? repo }

public func mergedActivity(_ detail: PullRequestDetail) -> Activity {
  Activity(
    id: "merged:\(detail.url)", kind: .merged, repoName: shortRepo(detail.repo), repoPath: nil,
    title: String(localized: "Merged", bundle: .module), subtitle: String(localized: "#\(String(detail.number)) into \(detail.base)", bundle: .module), symbol: "arrow.triangle.merge", count: nil, tint: .success, urgency: 20, lasts: 6,
    body: .pull(PullBody(number: detail.number, title: detail.title, repo: detail.repo, url: detail.url, author: detail.author, branch: detail.branch)))
}

public func reviewRequestedActivity(_ pr: PullRequest) -> Activity {
  Activity(
    id: "review:\(pr.url)", kind: .reviewRequested, repoName: shortRepo(pr.repo), repoPath: nil,
    title: String(localized: "Review requested", bundle: .module), subtitle: String(localized: "\(pr.author) asked for #\(String(pr.number))", bundle: .module), symbol: "person.crop.circle.badge.questionmark", count: nil, tint: .info, urgency: 30, lasts: 6,
    body: .pull(PullBody(number: pr.number, title: pr.title, repo: pr.repo, url: pr.url, author: pr.author, branch: pr.branch)))
}
