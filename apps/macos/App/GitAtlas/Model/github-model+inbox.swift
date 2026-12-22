import AppKit
import Foundation
import GitAtlasKit

struct InboxSummary {
  var unread = 0
  var total = 0
  var reviewRequested = 0
  var ciFailures = 0
}

extension GitHubModel {
  var unreadCount: Int { inbox.filter(\.unread).count }

  var inboxSummary: InboxSummary {
    let unread = inbox.filter(\.unread)
    return InboxSummary(unread: unread.count, total: inbox.count, reviewRequested: unread.filter { $0.reason == "review_requested" }.count, ciFailures: unread.filter { $0.reason == "ci_activity" }.count)
  }

  // The rows of the chosen tab with the inbox's own filters and search applied, newest first.
  func threads(_ tab: InboxTab) -> [GithubNotification] {
    var view = notificationView
    view.unreadOnly = tab == .unread
    view.participatingOnly = tab == .participating
    let text = inboxFilter.trimmingCharacters(in: .whitespaces).lowercased()
    return view.filter(inbox).filter { text.isEmpty || $0.title.lowercased().contains(text) || $0.repo.lowercased().contains(text) }
  }

  func thread(id: String?) -> GithubNotification? { inbox.first { $0.id == id } }

  // GitHub says "state changed" for a merge; the pull request itself says whether it was merged.
  func reasonLabel(_ item: GithubNotification) -> String {
    if item.reason == "state_change", let number = item.number, let state = details["\(item.repo)#\(number)"]?.state {
      switch state {
      case .merged: return "Merged"
      case .closed: return "Closed"
      case .open: break
      }
    }
    let text = reasonText(item.reason)
    return text.prefix(1).uppercased() + text.dropFirst()
  }

  func refreshInbox() async {
    guard isSignedIn else { return }
    do {
      switch try await pollNotifications(client(), etag: inboxEtag) {
      case .unchanged(let interval): pollInterval = interval
      case .updated(let items, let etag, let interval):
        inbox = items
        inboxEtag = etag
        pollInterval = interval
      }
      inboxLoaded = true
      inboxError = nil
      inboxRefreshed = AppClock.now
      await resolveStateChanges()
    } catch {
      let text = handle(error)
      if !text.isEmpty { inboxError = text }
    }
  }

  // The few threads that say "state changed" on a pull request are looked up, so the row can say Merged or Closed.
  private func resolveStateChanges() async {
    for item in inbox where item.subjectType == "PullRequest" && item.reason == "state_change" {
      guard let number = item.number, details["\(item.repo)#\(number)"] == nil else { continue }
      await loadDetail(repo: item.repo, number: number)
    }
  }

  // Open the thread on GitHub. Reading it there marks it read, so it is marked here too.
  func open(_ item: GithubNotification) {
    if let url = URL(string: item.webUrl) { NSWorkspace.shared.open(url) }
    guard item.unread, let index = inbox.firstIndex(where: { $0.id == item.id }) else { return }
    inbox[index].unread = false
    let client = client()
    Task { [id = item.id] in
      do { try await markNotificationRead(client, id: id) } catch {
        if let again = inbox.firstIndex(where: { $0.id == id }) { inbox[again].unread = true }
        inboxError = describe(error)
      }
    }
  }

  // Done takes threads out of the inbox. They are removed at once and put back if GitHub refuses.
  func markDone(_ ids: [String], mute: Bool = false) async {
    let removed = inbox.filter { ids.contains($0.id) }
    inbox.removeAll { ids.contains($0.id) }
    if let selected = selectedThread, ids.contains(selected) { selectedThread = nil }
    let client = client()
    let outcomes = (try? await mapConcurrently(removed, limit: 4) { item -> Bool in
      do {
        if mute { try await muteNotificationThread(client, id: item.id) }
        try await markNotificationDone(client, id: item.id)
        return true
      } catch { return false }
    }) ?? []
    let failed = zip(removed, outcomes).filter { !$0.1 }.map(\.0)
    if !failed.isEmpty {
      inbox = (inbox + failed).sorted(by: newestFirst)
      inboxEtag = nil
    }
    inboxError = failed.isEmpty ? nil : "GitHub did not accept \(failed.count == 1 ? "one thread" : "\(failed.count) threads"), so \(failed.count == 1 ? "it was" : "they were") put back."
  }
}
