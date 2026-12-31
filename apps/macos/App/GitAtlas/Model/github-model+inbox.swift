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
  // The threads the settings do not leave out. Badges and figures follow this list.
  var shownInbox: [GithubNotification] { inboxScope.shown(inbox) }
  // What the inbox page lists, with the left out ones when they are asked for.
  func listedInbox(_ pages: PageState) -> [GithubNotification] { pages.showHiddenThreads ? inbox : shownInbox }
  var hiddenThreadCount: Int { inbox.count - shownInbox.count }
  // The threads the count of what needs the person, and the widgets, are made from.
  var countedInbox: [GithubNotification] { inboxScope.counted(inbox) }

  var unreadCount: Int { shownInbox.filter(\.unread).count }

  var inboxSummary: InboxSummary {
    let shown = shownInbox
    let unread = shown.filter(\.unread)
    return InboxSummary(unread: unread.count, total: shown.count, reviewRequested: unread.filter { $0.reason == "review_requested" }.count, ciFailures: unread.filter { $0.reason == "ci_activity" }.count)
  }

  // The rows of the chosen tab with the inbox's own filters and search applied, newest first.
  func threads(_ tab: InboxTab, on pages: PageState, from source: [GithubNotification]? = nil) -> [GithubNotification] {
    var view = pages.notificationView
    view.unreadOnly = tab == .unread
    view.participatingOnly = tab == .participating
    let text = pages.inboxFilter.trimmingCharacters(in: .whitespaces).lowercased()
    return view.filter(source ?? listedInbox(pages)).filter { text.isEmpty || $0.title.lowercased().contains(text) || $0.repo.lowercased().contains(text) }
  }

  func thread(id: String?) -> GithubNotification? { inbox.first { $0.id == id } }

  // GitHub says "state changed" for a merge; the pull request itself says whether it was merged.
  func reasonLabel(_ item: GithubNotification) -> String {
    if item.reason == "state_change", let number = item.number, let state = details["\(item.repo)#\(number)"]?.state {
      switch state {
      case .merged: return String(localized: "Merged")
      case .closed: return String(localized: "Closed")
      case .open: break
      }
    }
    let text = reasonText(item.reason)
    return text.prefix(1).uppercased() + text.dropFirst()
  }

  func refreshInbox() async {
    guard isSignedIn else { return }
    do {
      let mode = inboxScope.mode
      let answer = try await pollNotifications(client(), etag: inboxEtag, mode: mode)
      // An answer to what is no longer asked is dropped; the read for the new choice is on its way.
      guard mode == inboxScope.mode else { return }
      switch answer {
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
    for pages in pageStates() where pages.selectedThread.map(ids.contains) == true { pages.selectedThread = nil }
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
    inboxError = failed.isEmpty ? nil : (failed.count == 1 ? String(localized: "GitHub did not accept one thread, so it was put back.") : String(localized: "GitHub did not accept \(failed.count) threads, so they were put back."))
  }
}
