import Foundation

// What the signed in person may do to one pull request and what the repository allows. Read apart from the conversation, so a
// field a server does not know costs the buttons and not the page. Anything absent reads as "not allowed".
public struct PullActions: Equatable, Sendable {
  public struct Thread: Equatable, Sendable {
    public var canReply: Bool
    public var canResolve: Bool
    public var canUnresolve: Bool
  }

  public var nodeId: String
  public var isOpen: Bool
  public var isDraft: Bool
  public var title: String
  public var body: String
  // The commit a review or a merge made from this reading is about.
  public var head: String
  public var canWrite: Bool
  // The methods the repository allows, in the order GitHub lists them.
  public var methods: [MergeMethod]
  public var canEnableAutoMerge: Bool
  public var canDisableAutoMerge: Bool
  public var autoMerge: MergeMethod?
  public var threads: [String: Thread]
  public var isOwn: Bool
  // Editing: GitHub lets the author and those with write access change the text and the state; labels need triage rights.
  public var canUpdate: Bool
  public var canTriage: Bool
  public var isMerged: Bool
  public var labels: [String]
  public var repoLabels: [RepoChoices.Label]
  // Logins asked to review and not yet answered. Teams are not listed.
  public var reviewers: [String]
  public var assignees: [String]
  // The first fifty the repository lets a pull request be assigned to, and its open milestones.
  public var assignable: [String]
  public var milestone: RepoChoices.Milestone?
  public var milestones: [RepoChoices.Milestone]
  // Reactions on the description, and what may be done to each comment, by its id.
  public var canReact: Bool
  public var reactions: [Reaction]
  public var comments: [String: CommentAccess]

  public var canEditLabels: Bool { canTriage && !isMerged }
  public var canEditReviewers: Bool { isOpen && canWrite }
  public var canChangeState: Bool { canUpdate && !isMerged }

  // As far as GitHub's answer says; the branch's rules are GitHub's to refuse.
  public var canMerge: Bool { isOpen && !isDraft && canWrite && !methods.isEmpty && !head.isEmpty }
  // Nobody approves or blocks their own pull request.
  public var reviewEvents: [ReviewEvent] { !isOpen ? [] : isOwn ? [.comment] : ReviewEvent.allCases }
}

private let commentFields = "id body viewerCanUpdate viewerCanDelete viewerCanReact reactionGroups { content viewerHasReacted reactors { totalCount } }"

let pullActionsDocument = """
query ($owner: String!, $name: String!, $number: Int!) {
  repository(owner: $owner, name: $name) {
    mergeCommitAllowed squashMergeAllowed rebaseMergeAllowed autoMergeAllowed viewerPermission
    labels(first: 100) { nodes { name color description } }
    assignableUsers(first: 50) { nodes { login } }
    milestones(first: 50, states: OPEN, orderBy: {field: DUE_DATE, direction: ASC}) { nodes { number title } }
    pullRequest(number: $number) {
      id state isDraft title body headRefOid viewerDidAuthor viewerCanUpdate viewerCanEnableAutoMerge viewerCanDisableAutoMerge
      labels(first: 50) { nodes { name } }
      reviewRequests(first: 30) { nodes { requestedReviewer { ... on User { login } } } }
      autoMergeRequest { mergeMethod }
      assignees(first: 10) { nodes { login } }
      milestone { number title }
      viewerCanReact reactionGroups { content viewerHasReacted reactors { totalCount } }
      comments(first: 50) { nodes { \(commentFields) } }
      reviewThreads(first: 30) { nodes { id viewerCanReply viewerCanResolve viewerCanUnresolve comments(first: 20) { nodes { \(commentFields) } } } }
    }
  }
}
"""

// Nil when GitHub gave no pull request or no id for it, which is when nothing can be done to it.
func mapPullActions(_ repository: JSON) -> PullActions? {
  let node = repository["pullRequest"]
  guard let id = node["id"].string, !id.isEmpty else { return nil }
  func flag(_ value: JSON) -> Bool { value.bool == true }
  let allowed: [(String, MergeMethod)] = [("mergeCommitAllowed", .merge), ("squashMergeAllowed", .squash), ("rebaseMergeAllowed", .rebase)]
  var threads: [String: PullActions.Thread] = [:]
  for thread in node["reviewThreads"]["nodes"].array {
    guard let threadId = thread["id"].string else { continue }
    threads[threadId] = .init(canReply: flag(thread["viewerCanReply"]), canResolve: flag(thread["viewerCanResolve"]), canUnresolve: flag(thread["viewerCanUnresolve"]))
  }
  var comments: [String: CommentAccess] = [:]
  for (comment, inThread) in node["comments"]["nodes"].array.map({ ($0, false) })
    + node["reviewThreads"]["nodes"].array.flatMap({ $0["comments"]["nodes"].array.map { ($0, true) } }) {
    if let (commentId, access) = mapCommentAccess(comment, inThread: inThread) { comments[commentId] = access }
  }
  func milestone(_ node: JSON) -> RepoChoices.Milestone? {
    guard let number = node["number"].int, let title = node["title"].string else { return nil }
    return .init(number: number, title: title)
  }
  return PullActions(
    nodeId: id, isOpen: node["state"].string == "OPEN", isDraft: flag(node["isDraft"]),
    title: node["title"].string ?? "", body: node["body"].string ?? "", head: node["headRefOid"].string ?? "",
    canWrite: ["ADMIN", "MAINTAIN", "WRITE"].contains(repository["viewerPermission"].string ?? ""),
    methods: allowed.filter { flag(repository[$0.0]) }.map(\.1),
    canEnableAutoMerge: flag(node["viewerCanEnableAutoMerge"]) && flag(repository["autoMergeAllowed"]),
    canDisableAutoMerge: flag(node["viewerCanDisableAutoMerge"]),
    autoMerge: node["autoMergeRequest"]["mergeMethod"].string.flatMap { MergeMethod(rawValue: $0.lowercased()) },
    threads: threads, isOwn: flag(node["viewerDidAuthor"]),
    canUpdate: flag(node["viewerCanUpdate"]),
    canTriage: ["ADMIN", "MAINTAIN", "WRITE", "TRIAGE"].contains(repository["viewerPermission"].string ?? ""),
    isMerged: node["state"].string == "MERGED",
    labels: node["labels"]["nodes"].array.compactMap { $0["name"].string },
    repoLabels: repository["labels"]["nodes"].array.compactMap { label in
      label["name"].string.map { .init(name: $0, color: label["color"].string ?? "", description: label["description"].string ?? "") }
    },
    reviewers: node["reviewRequests"]["nodes"].array.compactMap { $0["requestedReviewer"]["login"].string },
    assignees: node["assignees"]["nodes"].array.compactMap { $0["login"].string },
    assignable: repository["assignableUsers"]["nodes"].array.compactMap { $0["login"].string },
    milestone: milestone(node["milestone"]), milestones: repository["milestones"]["nodes"].array.compactMap(milestone),
    canReact: flag(node["viewerCanReact"]), reactions: mapReactions(node["reactionGroups"]), comments: comments)
}

// Nil when this token cannot see the pull request, or when `repo` is not "owner/name".
public func fetchPullActions(_ client: GitHubClient, repo: String, number: Int) async throws -> PullActions? {
  let parts = repo.split(separator: "/", omittingEmptySubsequences: false)
  guard parts.count == 2, parts.allSatisfy({ !$0.isEmpty }) else { return nil }
  let answer = try await client.graphql(pullActionsDocument, variables: ["owner": .string(String(parts[0])), "name": .string(String(parts[1])), "number": .number(Double(number))])
  return mapPullActions(answer.data["repository"])
}
