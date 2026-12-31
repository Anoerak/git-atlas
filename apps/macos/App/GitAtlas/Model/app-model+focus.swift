import Foundation
import GitAtlasKit

// What a click on a part of the status line goes to.
enum PullFocus { case open, needYou, failing, changesRequested }
enum InboxFocus { case unread, all, reviewRequested, ciFailures }

extension AppModel {
  // Shows the pull requests behind a number and selects one of them. Another click on the same number goes to the next one.
  func focus(_ target: PullFocus) {
    let sections = github.sections
    let scope: PullsScope
    var wanted: [String] = []
    switch target {
    case .open:
      place = .pulls(.allOpen)
      return
    case .needYou:
      scope = .needsYou
      wanted = github.groups(scope, on: pages).flatMap(\.prs).map(\.url)
    case .failing:
      scope = .mine
      wanted = (sections?[.mine]?.prs ?? []).filter { $0.checks == .failure }.map(\.url)
    case .changesRequested:
      scope = .mine
      wanted = (sections?[.mine]?.prs ?? []).filter { $0.review == .changesRequested }.map(\.url)
    }
    place = .pulls(scope)
    // A filter that hides the pull request would make the click look like nothing happened.
    if let first = wanted.first, !github.groups(scope, on: pages).flatMap(\.prs).contains(where: { $0.url == first }) {
      pages.prView = PrView()
      pages.pullsFilter = ""
    }
    pages.selectedPull = next(in: wanted, after: pages.selectedPull)
    pages.revealTick += 1
    expandGroup(of: pages.selectedPull, in: scope)
  }

  func focus(_ target: InboxFocus) {
    var wanted: [String] = []
    switch target {
    case .unread: place = .inbox(.unread)
    case .all: place = .inbox(.all)
    case .reviewRequested, .ciFailures:
      let reason = target == .reviewRequested ? "review_requested" : "ci_activity"
      wanted = github.shownInbox.filter { $0.unread && $0.reason == reason }.map(\.id)
      place = .inbox(.unread)
      if let first = wanted.first, !github.threads(.unread, on: pages).contains(where: { $0.id == first }) {
        pages.notificationView = NotificationView()
        pages.inboxFilter = ""
      }
    }
    if !wanted.isEmpty {
      pages.selectedThread = next(in: wanted, after: pages.selectedThread)
      pages.revealTick += 1
    }
  }

  // A pull request inside a collapsed group would be selected without being seen.
  private func expandGroup(of url: String?, in scope: PullsScope) {
    guard let url, let title = github.groups(scope, on: pages).first(where: { group in group.prs.contains { $0.url == url } })?.title else { return }
    var titles = AppDefaults.collapsed(StoreKey.collapsedPullGroups)
    if titles.remove(title) != nil { AppDefaults.setCollapsed(titles, for: StoreKey.collapsedPullGroups) }
  }

  private func next(in ids: [String], after current: String?) -> String? {
    guard let current, let index = ids.firstIndex(of: current) else { return ids.first }
    return ids[(index + 1) % ids.count]
  }
}
