import Foundation
import GitAtlasKit

private let detailMaxAge: TimeInterval = 30

extension GitHubModel {
  func detail(repo: String, number: Int) -> PullRequestDetail? { details["\(repo)#\(number)"] }

  // Fetched when a pull request is selected and kept for a short while, so moving through the rows costs one call each.
  func loadDetail(repo: String, number: Int, force: Bool = false) async {
    let key = "\(repo)#\(number)"
    if !force, details[key] != nil, Date().timeIntervalSince(detailFetchedAt[key] ?? .distantPast) < detailMaxAge { return }
    detailFetchedAt[key] = Date()
    do {
      if let found = try await fetchPullRequestDetail(client(), repo: repo, number: number) {
        details[key] = found
        detailErrors[key] = nil
      } else {
        detailErrors[key] = String(localized: "GitHub has no such pull request, or the token cannot see it.")
      }
    } catch {
      let text = handle(error)
      if !text.isEmpty { detailErrors[key] = text }
    }
  }

  // The selected row's checks change while it is open, so the loop refreshes them.
  func refreshSelectedDetail() async {
    if let pr = pull(url: selectedPull) { await loadDetail(repo: pr.repo, number: pr.number, force: true) }
    if let item = thread(id: selectedThread), item.subjectType == "PullRequest", let number = item.number { await loadDetail(repo: item.repo, number: number, force: true) }
  }
}
