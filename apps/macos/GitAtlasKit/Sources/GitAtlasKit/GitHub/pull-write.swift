import Foundation

// What can be written to a pull request from the app: a comment, a reply, a review, a merge and auto-merge. Each call is made
// once, since a repeat after a lost answer could post twice, and a refusal comes back as GitHub's own sentence. The text a
// person typed goes in the JSON body and nowhere else.

private let maxText = 65_536
private let maxTitle = 256

public enum MergeMethod: String, CaseIterable, Sendable {
  case merge, squash, rebase

  var graphql: String { rawValue.uppercased() }

  public var label: String {
    switch self {
    case .merge: "Create a merge commit"
    case .squash: "Squash and merge"
    case .rebase: "Rebase and merge"
    }
  }

  // Rebase keeps the commits as they are, so it has no message of its own.
  public var hasMessage: Bool { self != .rebase }
}

public enum ReviewEvent: String, CaseIterable, Sendable {
  case comment = "COMMENT"
  case approve = "APPROVE"
  case requestChanges = "REQUEST_CHANGES"

  public var label: String {
    switch self {
    case .comment: "Comment"
    case .approve: "Approve"
    case .requestChanges: "Request changes"
    }
  }

  // GitHub refuses a comment or a change request with no text; an approval may go without.
  public var needsText: Bool { self != .approve }
}

public struct MergeRequest: Equatable, Sendable {
  public var method: MergeMethod
  public var title: String?
  public var message: String?
  // The head the person looked at: GitHub refuses the merge if a push moved it since.
  public var head: String

  public init(method: MergeMethod, title: String? = nil, message: String? = nil, head: String) {
    self.method = method
    self.title = title
    self.message = message
    self.head = head
  }
}

private func refused(_ text: String) -> GitHubError { .api(text) }

private func textOf(_ text: String, _ what: String) throws -> String {
  if text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { throw refused("The \(what) is empty.") }
  if text.unicodeScalars.count > maxText { throw refused("The \(what) is longer than \(maxText) characters.") }
  return text
}

private func titleOf(_ text: String) throws -> String {
  let title = text.trimmingCharacters(in: .whitespacesAndNewlines)
  if title.isEmpty { throw refused("The title is empty.") }
  if title.unicodeScalars.count > maxTitle || title.unicodeScalars.contains(where: CharacterSet.controlCharacters.contains) {
    throw refused("The title is longer than \(maxTitle) characters or has more than one line.")
  }
  return title
}

private func nameOK(_ text: Substring) -> Bool {
  let allowed = CharacterSet(charactersIn: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._")
  return !text.isEmpty && text.count <= 100 && text != "." && text != ".." && text.unicodeScalars.allSatisfy(allowed.contains)
}

// An id or a commit as GitHub gave it, checked so nothing else reaches a request.
private func idOf(_ id: String) throws -> String {
  let allowed = CharacterSet(charactersIn: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-=")
  guard !id.isEmpty, id.count <= 200, id.unicodeScalars.allSatisfy(allowed.contains) else { throw refused("GitHub did not give an id for this.") }
  return id
}

// "owner/name" and a number, checked so that nothing but a name reaches the address.
private func repoPath(_ repo: String, _ number: Int) throws -> String {
  guard let root = repoRoot(repo), number > 0 else { throw refused("That is not a pull request of a repository.") }
  return root
}

private func repoRoot(_ repo: String) -> String? {
  let parts = repo.split(separator: "/", omittingEmptySubsequences: false)
  return parts.count == 2 && parts.allSatisfy(nameOK) ? "/repos/\(parts[0])/\(parts[1])" : nil
}

// Label and user names go to GitHub as they are typed, within what a name can be.
private func namesOf(_ names: [String], _ what: String) throws -> [JSON] {
  var out: [String] = []
  for name in names.map({ $0.trimmingCharacters(in: .whitespaces) }) {
    if name.isEmpty || name.unicodeScalars.count > 100 || name.unicodeScalars.contains(where: CharacterSet.controlCharacters.contains) {
      throw refused("A \(what) is not a name GitHub accepts.")
    }
    if !out.contains(name) { out.append(name) }
  }
  if out.isEmpty { throw refused("No \(what) was given.") }
  return out.map(JSON.string)
}

private let replyMutation = "mutation($id: ID!, $body: String!) { addPullRequestReviewThreadReply(input: {pullRequestReviewThreadId: $id, body: $body}) { comment { id } } }"
private let resolveMutation = "mutation($id: ID!) { resolveReviewThread(input: {threadId: $id}) { thread { id } } }"
private let unresolveMutation = "mutation($id: ID!) { unresolveReviewThread(input: {threadId: $id}) { thread { id } } }"
private let autoMergeOnMutation = "mutation($id: ID!, $method: PullRequestMergeMethod!, $title: String, $body: String, $head: GitObjectID) { enablePullRequestAutoMerge(input: {pullRequestId: $id, mergeMethod: $method, commitHeadline: $title, commitBody: $body, expectedHeadOid: $head}) { pullRequest { id } } }"
private let autoMergeOffMutation = "mutation($id: ID!) { disablePullRequestAutoMerge(input: {pullRequestId: $id}) { pullRequest { id } } }"

public func addPullComment(_ client: GitHubClient, repo: String, number: Int, text: String) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/issues/\(number)/comments")
  _ = try await client.restWrite("POST", url, body: .object(["body": .string(try textOf(text, "comment"))]))
}

public func replyInThread(_ client: GitHubClient, threadId: String, text: String) async throws {
  try await client.mutate(replyMutation, field: "addPullRequestReviewThreadReply", variables: ["id": .string(try idOf(threadId)), "body": .string(try textOf(text, "reply"))])
}

public func resolveThread(_ client: GitHubClient, threadId: String, resolve: Bool) async throws {
  try await client.mutate(resolve ? resolveMutation : unresolveMutation, field: resolve ? "resolveReviewThread" : "unresolveReviewThread", variables: ["id": .string(try idOf(threadId))])
}

public func submitReview(_ client: GitHubClient, repo: String, number: Int, event: ReviewEvent, text: String, head: String) async throws {
  var body: [String: JSON] = ["event": .string(event.rawValue)]
  if event.needsText || !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty { body["body"] = .string(try textOf(text, "review")) }
  // The review is of the commit the person looked at, not of whatever was pushed since.
  if !head.isEmpty { body["commit_id"] = .string(try idOf(head)) }
  let url = client.resolve("\(try repoPath(repo, number))/pulls/\(number)/reviews")
  _ = try await client.restWrite("POST", url, body: .object(body))
}

public func mergePull(_ client: GitHubClient, repo: String, number: Int, request: MergeRequest) async throws {
  var body: [String: JSON] = ["merge_method": .string(request.method.rawValue), "sha": .string(try idOf(request.head))]
  if request.method.hasMessage {
    if let title = request.title { body["commit_title"] = .string(try titleOf(title)) }
    if let message = request.message {
      if message.unicodeScalars.count > maxText { throw refused("The message is longer than \(maxText) characters.") }
      body["commit_message"] = .string(message)
    }
  }
  let url = client.resolve("\(try repoPath(repo, number))/pulls/\(number)/merge")
  let answer = try await client.restWrite("PUT", url, body: .object(body))
  // A 200 that says it did not merge is a refusal too.
  if answer["merged"].bool == false { throw refused(answer["message"].string ?? "GitHub did not merge the pull request.") }
}

// A request turns auto-merge on with its method and message; nil turns it off.
public func setAutoMerge(_ client: GitHubClient, nodeId: String, on request: MergeRequest?) async throws {
  let id = try idOf(nodeId)
  guard let request else {
    return try await client.mutate(autoMergeOffMutation, field: "disablePullRequestAutoMerge", variables: ["id": .string(id)])
  }
  var variables: [String: JSON] = ["id": .string(id), "method": .string(request.method.graphql), "head": .string(try idOf(request.head))]
  if request.method.hasMessage {
    if let title = request.title { variables["title"] = .string(try titleOf(title)) }
    if let message = request.message { variables["body"] = .string(message) }
  }
  try await client.mutate(autoMergeOnMutation, field: "enablePullRequestAutoMerge", variables: variables)
}

// What a new pull request is made of. The head is a branch of the same repository; a fork is not offered.
public struct NewPull: Equatable, Sendable {
  public var title: String
  public var body: String
  public var head: String
  public var base: String
  public var draft: Bool

  public init(title: String, body: String, head: String, base: String, draft: Bool) {
    self.title = title
    self.body = body
    self.head = head
    self.base = base
    self.draft = draft
  }
}

public struct CreatedPull: Equatable, Sendable {
  public var number: Int
  public var url: String
}

// A branch name that Git accepts and that cannot be taken for an option or an address.
public func isValidRefName(_ name: String) -> Bool {
  !name.isEmpty && name.utf8.count <= 255 && !name.hasPrefix("-") && !name.hasPrefix("/") && !name.hasSuffix("/") && !name.hasSuffix(".")
    && !name.hasSuffix(".lock") && !name.contains("..") && !name.contains("//") && !name.contains("@{") && name != "@"
    && !name.unicodeScalars.contains { CharacterSet.controlCharacters.contains($0) || " ~^:?*[\\".unicodeScalars.contains($0) }
}

// The branch has to be on the remote already; GitHub's own sentence says so when it is not.
public func createPull(_ client: GitHubClient, repo: String, new: NewPull) async throws -> CreatedPull {
  guard isValidRefName(new.head), isValidRefName(new.base) else { throw refused("A branch name is not one Git accepts.") }
  if new.head == new.base { throw refused("The branch and the one it goes into are the same.") }
  if new.body.unicodeScalars.count > maxText { throw refused("The description is longer than \(maxText) characters.") }
  guard let root = repoRoot(repo) else { throw refused("That is not a repository.") }
  let body: [String: JSON] = ["title": .string(try titleOf(new.title)), "body": .string(new.body), "head": .string(new.head), "base": .string(new.base), "draft": .bool(new.draft)]
  let answer = try await client.restWrite("POST", client.resolve("\(root)/pulls"), body: .object(body))
  guard let number = answer["number"].int, let url = answer["html_url"].string else { throw refused("GitHub did not say which pull request it made. Look on GitHub before trying again.") }
  return CreatedPull(number: number, url: url)
}

public func addLabels(_ client: GitHubClient, repo: String, number: Int, labels: [String]) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/issues/\(number)/labels")
  _ = try await client.restWrite("POST", url, body: .object(["labels": .array(try namesOf(labels, "label"))]))
}

public func addAssignees(_ client: GitHubClient, repo: String, number: Int, logins: [String]) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/issues/\(number)/assignees")
  _ = try await client.restWrite("POST", url, body: .object(["assignees": .array(try namesOf(logins, "assignee"))]))
}

// Nil takes the milestone off.
public func setMilestone(_ client: GitHubClient, repo: String, number: Int, milestone: Int?) async throws {
  if let milestone, milestone <= 0 { throw refused("That is not a milestone.") }
  let url = client.resolve("\(try repoPath(repo, number))/issues/\(number)")
  _ = try await client.restWrite("PATCH", url, body: .object(["milestone": milestone.map { .number(Double($0)) } ?? .null]))
}

private let readyMutation = "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { pullRequest { id } } }"
private let draftMutation = "mutation($id: ID!) { convertPullRequestToDraft(input: {pullRequestId: $id}) { pullRequest { id } } }"

// What of a pull request is changed; nil stays as it is. An empty description is allowed: it clears it.
public struct PullEdit: Equatable, Sendable {
  public var title: String?
  public var body: String?
  public var open: Bool?

  public init(title: String? = nil, body: String? = nil, open: Bool? = nil) {
    self.title = title
    self.body = body
    self.open = open
  }
}

public func editPull(_ client: GitHubClient, repo: String, number: Int, edit: PullEdit) async throws {
  var body: [String: JSON] = [:]
  if let title = edit.title { body["title"] = .string(try titleOf(title)) }
  if let text = edit.body {
    if text.unicodeScalars.count > maxText { throw refused("The description is longer than \(maxText) characters.") }
    body["body"] = .string(text)
  }
  if let open = edit.open { body["state"] = .string(open ? "open" : "closed") }
  if body.isEmpty { throw refused("Nothing was changed.") }
  _ = try await client.restWrite("PATCH", client.resolve("\(try repoPath(repo, number))/pulls/\(number)"), body: .object(body))
}

public func removeLabel(_ client: GitHubClient, repo: String, number: Int, label: String) async throws {
  // A label may hold spaces or a slash, so it is escaped as one piece of the address.
  let allowed = CharacterSet(charactersIn: "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_")
  guard case .string(let name) = try namesOf([label], "label")[0], let escaped = name.addingPercentEncoding(withAllowedCharacters: allowed) else {
    throw refused("A label is not a name GitHub accepts.")
  }
  _ = try await client.restWrite("DELETE", client.resolve("\(try repoPath(repo, number))/issues/\(number)/labels/\(escaped)"), body: nil)
}

public func requestReviewers(_ client: GitHubClient, repo: String, number: Int, logins: [String]) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/pulls/\(number)/requested_reviewers")
  _ = try await client.restWrite("POST", url, body: .object(["reviewers": .array(try namesOf(logins, "reviewer"))]))
}

public func removeReviewers(_ client: GitHubClient, repo: String, number: Int, logins: [String]) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/pulls/\(number)/requested_reviewers")
  _ = try await client.restWrite("DELETE", url, body: .object(["reviewers": .array(try namesOf(logins, "reviewer"))]))
}

public func setDraft(_ client: GitHubClient, nodeId: String, draft: Bool) async throws {
  try await client.mutate(draft ? draftMutation : readyMutation, field: draft ? "convertPullRequestToDraft" : "markPullRequestReadyForReview", variables: ["id": .string(try idOf(nodeId))])
}

public func removeAssignees(_ client: GitHubClient, repo: String, number: Int, logins: [String]) async throws {
  let url = client.resolve("\(try repoPath(repo, number))/issues/\(number)/assignees")
  _ = try await client.restWrite("DELETE", url, body: .object(["assignees": .array(try namesOf(logins, "assignee"))]))
}

private let editCommentMutation = "mutation($id: ID!, $body: String!) { updateIssueComment(input: {id: $id, body: $body}) { issueComment { id } } }"
private let editThreadCommentMutation = "mutation($id: ID!, $body: String!) { updatePullRequestReviewComment(input: {pullRequestReviewCommentId: $id, body: $body}) { pullRequestReviewComment { id } } }"
private let deleteCommentMutation = "mutation($id: ID!) { deleteIssueComment(input: {id: $id}) { clientMutationId } }"
private let deleteThreadCommentMutation = "mutation($id: ID!) { deletePullRequestReviewComment(input: {id: $id}) { clientMutationId } }"
private let reactMutation = "mutation($id: ID!, $content: ReactionContent!) { addReaction(input: {subjectId: $id, content: $content}) { reaction { content } } }"
private let unreactMutation = "mutation($id: ID!, $content: ReactionContent!) { removeReaction(input: {subjectId: $id, content: $content}) { reaction { content } } }"

public func editComment(_ client: GitHubClient, id: String, inThread: Bool, text: String) async throws {
  try await client.mutate(
    inThread ? editThreadCommentMutation : editCommentMutation, field: inThread ? "updatePullRequestReviewComment" : "updateIssueComment",
    variables: ["id": .string(try idOf(id)), "body": .string(try textOf(text, "comment"))])
}

public func deleteComment(_ client: GitHubClient, id: String, inThread: Bool) async throws {
  try await client.mutate(
    inThread ? deleteThreadCommentMutation : deleteCommentMutation, field: inThread ? "deletePullRequestReviewComment" : "deleteIssueComment",
    variables: ["id": .string(try idOf(id))])
}

// Puts the person's reaction on a comment or on the pull request itself, or takes it back.
public func setReaction(_ client: GitHubClient, subjectId: String, kind: ReactionKind, on: Bool) async throws {
  try await client.mutate(
    on ? reactMutation : unreactMutation, field: on ? "addReaction" : "removeReaction",
    variables: ["id": .string(try idOf(subjectId)), "content": .string(kind.rawValue)])
}
