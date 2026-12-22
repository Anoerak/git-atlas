import Foundation

// What the user chose to see in the inbox. An empty list means "do not filter on this".
public struct NotificationView: Sendable, Equatable, Codable {
  public var unreadOnly = false
  // GitHub's own "participating" filter is not fetched; this is every reason except watching a repository.
  public var participatingOnly = false
  public var reasons: [String] = []
  public var types: [String] = []
  public var repos: [String] = []

  public init() {}

  public var isFiltering: Bool { unreadOnly || participatingOnly || !reasons.isEmpty || !types.isEmpty || !repos.isEmpty }

  // Within one kind of filter any value matches; across kinds all of them must.
  public func filter(_ items: [GithubNotification]) -> [GithubNotification] {
    func any(_ values: [String], _ value: String) -> Bool { values.isEmpty || values.contains(value) }
    return items.filter {
      (!unreadOnly || $0.unread) && (!participatingOnly || $0.reason != "subscribed")
        && any(reasons, $0.reason) && any(types, $0.subjectType) && any(repos, $0.repo)
    }.sorted(by: newestFirst)
  }
}
