import Foundation
import GitAtlasKit

// An edit or a deletion asked for on the page, waiting for the person to go through with it.
struct CommentRequest: Identifiable, Equatable {
  var action: PageAction
  var id: String
  var repo: String
  var number: Int
  var access: CommentAccess
}

// What is written to a pull request from its panel.
extension GitHubModel {
  func loadActions(repo: String, number: Int) async {
    let key = "\(repo)#\(number)"
    do {
      let found = try await fetchPullActions(client(), repo: repo, number: number)
      // New commits make the diffs that were read out of date: a review is not to be given on those.
      if let before = pullActions[key]?.head, before != found?.head { pullPatches[key] = nil }
      pullActions[key] = found
    } catch {
      _ = handle(error)
    }
  }

  // Makes one write and reads what it changed, whether or not it went through: when the answer is lost on the way, only
  // GitHub can say whether it did. True when GitHub accepted it.
  @discardableResult
  func write(repo: String, number: Int, _ change: (GitHubClient) async throws -> Void) async -> Bool {
    guard !writing else { return false }
    let key = "\(repo)#\(number)"
    writing = true
    writeErrors[key] = nil
    defer { writing = false }
    var done = false
    do {
      try await change(client())
      done = true
    } catch {
      let text = handle(error)
      if !text.isEmpty { writeErrors[key] = text }
    }
    await loadConversation(repo: repo, number: number, force: true)
    await loadActions(repo: repo, number: number)
    await loadDetail(repo: repo, number: number, force: true)
    if done { await refreshPulls() }
    return done
  }

  func projects(repo: String, number: Int) async throws -> PullProjects {
    try await fetchPullProjects(client(), repo: repo, number: number)
  }

  // The comment box sends a reply when a thread is chosen, each with its own draft.
  func sendComment(repo: String, number: Int) async {
    let key = "\(repo)#\(number)"
    let thread = replyTargets[key]
    let slot = thread ?? key
    let text = commentDrafts[slot] ?? ""
    let sent = await write(repo: repo, number: number) {
      if let thread {
        try await replyInThread($0, threadId: thread, text: text)
      } else {
        try await addPullComment($0, repo: repo, number: number, text: text)
      }
    }
    if sent {
      commentDrafts[slot] = nil
      replyTargets[key] = nil
    }
  }

  func followPageLink(_ request: PageRequest, repo: String, number: Int, on pages: PageState) {
    let key = "\(repo)#\(number)"
    switch request.action {
    case .reply: replyTargets[key] = request.id
    case .resolve, .unresolve:
      Task { await write(repo: repo, number: number) { try await resolveThread($0, threadId: request.id, resolve: request.action == .resolve) } }
    case .react, .unreact:
      guard let kind = request.reaction else { return }
      Task { await write(repo: repo, number: number) { try await setReaction($0, subjectId: request.id, kind: kind, on: request.action == .react) } }
    case .edit, .delete:
      guard let access = pullActions[key]?.comments[request.id] else { return }
      writeErrors[key] = nil
      pages.commentRequest = CommentRequest(action: request.action, id: request.id, repo: repo, number: number, access: access)
    }
  }

  func delete(_ request: CommentRequest) {
    Task { await write(repo: request.repo, number: request.number) { try await deleteComment($0, id: request.id, inThread: request.access.inThread) } }
  }
}
