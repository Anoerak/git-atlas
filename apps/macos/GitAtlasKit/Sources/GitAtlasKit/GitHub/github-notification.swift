import Foundation

public struct GithubNotification: Codable, Sendable, Equatable, Identifiable {
  public var id: String
  public var unread: Bool
  // GitHub's reason, such as review_requested, mention, assign or ci_activity.
  public var reason: String
  public var updatedAt: String
  public var title: String
  // Issue, PullRequest, CheckSuite, Commit, Release, Discussion, ...
  public var subjectType: String
  public var repo: String
  // Page in the browser for the thread.
  public var webUrl: String
  // Pull request or issue number; other kinds of thread have none.
  public var number: Int?
}

private func lastSegment(_ url: String?) -> String? { url?.split(separator: "/").last.map(String.init) }

// The subject only carries API URLs, so the page in the browser is rebuilt from the repository's own page.
private func webURL(repoPage: String, type: String, reason: String, subjectURL: String?) -> String {
  let last = lastSegment(subjectURL)
  switch type {
  case "PullRequest": return last.map { "\(repoPage)/pull/\($0)" } ?? repoPage
  case "Issue": return last.map { "\(repoPage)/issues/\($0)" } ?? repoPage
  case "Commit": return last.map { "\(repoPage)/commit/\($0)" } ?? repoPage
  case "CheckSuite": return "\(repoPage)/actions"
  case "Release": return "\(repoPage)/releases"
  case "Discussion": return "\(repoPage)/discussions"
  // A security alert has no page of its own in the subject, so it goes to the repository's alerts.
  default: return reason == "security_alert" ? "\(repoPage)/security/dependabot" : repoPage
  }
}

public func mapNotification(_ node: JSON) -> GithubNotification? {
  guard node.isObject, let id = node["id"].string, let repo = node["repository"]["full_name"].string, let repoPage = node["repository"]["html_url"].string else { return nil }
  let type = node["subject"]["type"].string ?? "Unknown"
  let subjectURL = node["subject"]["url"].string
  let number = (type == "PullRequest" || type == "Issue") ? lastSegment(subjectURL).flatMap { Int($0) } : nil
  return GithubNotification(
    id: id, unread: node["unread"].bool == true, reason: node["reason"].string ?? "", updatedAt: node["updated_at"].string ?? "",
    title: node["subject"]["title"].string ?? "(no title)", subjectType: type, repo: repo,
    webUrl: webURL(repoPage: repoPage, type: type, reason: node["reason"].string ?? "", subjectURL: subjectURL), number: (number ?? 0) > 0 ? number : nil
  )
}

private let reasonTexts = [
  "approval_requested": "approval requested", "assign": "assigned to you", "author": "you opened it", "ci_activity": "CI activity",
  "comment": "new comment", "invitation": "invitation", "manual": "you subscribed", "mention": "mentioned you",
  "review_requested": "review requested", "security_alert": "security alert", "state_change": "state changed",
  "subscribed": "you are watching", "team_mention": "your team was mentioned",
]
private let typeTexts = ["PullRequest": "Pull request", "Issue": "Issue", "CheckSuite": "CI run", "Commit": "Commit", "Release": "Release", "Discussion": "Discussion"]

// Every reason GitHub gives for a thread, for the switches that leave one out.
public let notificationReasons = reasonTexts.keys.sorted()

public func reasonText(_ reason: String) -> String {
  reasonTexts[reason] ?? (reason.isEmpty ? "notification" : reason.replacingOccurrences(of: "_", with: " "))
}
public func typeText(_ type: String) -> String { typeTexts[type] ?? type }

public func newestFirst(_ left: GithubNotification, _ right: GithubNotification) -> Bool {
  let l = parseTimestamp(left.updatedAt), r = parseTimestamp(right.updatedAt)
  if let l, let r, l != r { return l > r }
  return left.id.compare(right.id, options: .numeric) == .orderedDescending
}
