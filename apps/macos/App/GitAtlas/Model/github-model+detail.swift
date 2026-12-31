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

  // The selected rows' checks change while they are open, so the loop refreshes them, once each however many windows show one.
  func refreshSelectedDetail() async {
    var wanted: [String: (repo: String, number: Int)] = [:]
    for pages in pageStates() {
      if let pr = pull(url: pages.selectedPull) { wanted["\(pr.repo)#\(pr.number)"] = (pr.repo, pr.number) }
      if let item = thread(id: pages.selectedThread), item.subjectType == "PullRequest", let number = item.number { wanted["\(item.repo)#\(number)"] = (item.repo, number) }
    }
    for (_, pr) in wanted { await loadDetail(repo: pr.repo, number: pr.number, force: true) }
  }
}
