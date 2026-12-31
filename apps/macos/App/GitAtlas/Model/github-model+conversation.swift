import Foundation
import GitAtlasKit

private let conversationMaxAge: TimeInterval = 60

// The conversation of the selected pull request and the patches of its files, read when the panel under the table asks for them.
extension GitHubModel {
  func conversation(repo: String, number: Int) -> PullConversation? { conversations["\(repo)#\(number)"] }

  func loadConversation(repo: String, number: Int, force: Bool = false) async {
    let key = "\(repo)#\(number)"
    if !force, conversations[key] != nil, Date().timeIntervalSince(conversationFetchedAt[key] ?? .distantPast) < conversationMaxAge { return }
    conversationFetchedAt[key] = Date()
    do {
      if let found = try await fetchPullConversation(client(), repo: repo, number: number) {
        conversations[key] = found
        conversationErrors[key] = nil
      } else {
        conversationErrors[key] = String(localized: "GitHub has no such pull request, or the token cannot see it.")
      }
    } catch {
      let text = handle(error)
      if !text.isEmpty { conversationErrors[key] = text }
    }
  }

  // A click on a file of the pull request: the panel shows its diff. The patches of all files come in one read and stay for the session.
  func openPullFile(_ path: String, repo: String, number: Int, on pages: PageState) async {
    let key = "\(repo)#\(number)"
    pages.openPullFile = path
    pages.pullPanelOpen = true
    guard pullPatches[key] == nil else { return }
    do {
      pullPatches[key] = try await fetchPullFilePatches(client(), repo: repo, number: number)
      patchErrors[key] = nil
    } catch {
      let text = handle(error)
      if !text.isEmpty { patchErrors[key] = text }
    }
  }

  func patch(repo: String, number: Int, path: String) -> PullFilePatch? { pullPatches["\(repo)#\(number)"]?.first { $0.path == path } }
}
