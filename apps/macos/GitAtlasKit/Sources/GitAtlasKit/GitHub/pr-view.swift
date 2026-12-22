import Foundation

// What the user chose to see in the pull request table. An empty list means "do not filter on this".
public struct PrView: Sendable, Equatable, Codable {
  public var attentionOnly = false
  public var checks: [ChecksState] = []
  public var reviews: [ReviewState] = []
  public var states: [String] = []
  public var repos: [String] = []
  public var authors: [String] = []

  public init() {}

  public var isFiltering: Bool { attentionOnly || !checks.isEmpty || !reviews.isEmpty || !states.isEmpty || !repos.isEmpty || !authors.isEmpty }

  // Within one kind of filter any value matches; across kinds all of them must.
  public func matches(_ pr: PullRequest) -> Bool {
    func any<V: Equatable>(_ values: [V], _ value: V) -> Bool { values.isEmpty || values.contains(value) }
    return (!attentionOnly || needsAttention(pr)) && any(checks, pr.checks) && any(reviews, pr.review)
      && any(states, prState(pr).rawValue) && any(repos, pr.repo) && any(authors, pr.author)
  }
}
