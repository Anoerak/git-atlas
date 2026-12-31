import AppKit
import GitAtlasKit
import SwiftUI

// The notifications of one sidebar item: tabs and filters on top, the table, and the selected thread in the inspector.
struct InboxView: View {
  @Environment(AppModel.self) private var app
  let tab: InboxTab
  @AppStorage("showThreadDetails", store: AppDefaults.store) private var inspecting = true
  @State private var searching = false

  var body: some View {
    let github = app.github
    @Bindable var pages = app.pages
    GitHubGate {
      BottomPanel(isOpen: pages.pullPanelOpen && pullThread(github) != nil, key: StoreKey.pullPanelHeight, standard: 520) {
        VStack(spacing: 0) {
          InboxFilterBar(github: github, pages: pages, tab: Binding(get: { tab }, set: { app.place = .inbox($0) }))
          if let problem = github.inboxError { Note(text: problem, isError: true) }
          InboxTable(github: github, tab: tab)
        }
      } panel: {
        if let item = pullThread(github), let number = item.number { PullPanel(github: github, repo: item.repo, number: number) }
      }
      .onChange(of: pages.selectedThread) {
        pages.openPullFile = nil
        pages.pullPanelOpen = true
      }
      .inspector(isPresented: $inspecting) { inspector(github).lookBackground(.surface).inspectorColumnWidth(min: 300, ideal: 340, max: 480) }
      .searchable(text: $pages.inboxFilter, isPresented: $searching, placement: .toolbar, prompt: "Filter")
      // The Find command of the menu bar puts the cursor in the field.
      .onChange(of: app.findRequest) { searching = true }
      .toolbar {
        ToolbarItem(placement: .primaryAction) { AccountMenu() }
        ToolbarItem(placement: .primaryAction) {
          Button { pages.pullPanelOpen.toggle() } label: { Label("Conversation", systemImage: "rectangle.bottomhalf.inset.filled") }.help("Show or hide the conversation panel")
        }
        ToolbarItem(placement: .primaryAction) {
          Button { inspecting.toggle() } label: { Label("Details", systemImage: "sidebar.trailing") }.help("Show or hide the thread details")
        }
      }
    }
  }

  // The selected notification when it is about a pull request, which has a conversation to show.
  private func pullThread(_ github: GitHubModel) -> GithubNotification? {
    github.thread(id: app.pages.selectedThread).flatMap { $0.subjectType == "PullRequest" && $0.number != nil ? $0 : nil }
  }

  @ViewBuilder private func inspector(_ github: GitHubModel) -> some View {
    if let item = github.thread(id: app.pages.selectedThread) {
      ThreadInspector(github: github, item: item).id(item.id)
    } else {
      Text("Select a notification to read it here.").foregroundStyle(Theme.muted).padding(14).frame(maxHeight: .infinity, alignment: .top)
    }
  }
}

struct InboxStatusLine: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel

  var body: some View {
    let summary = github.inboxSummary
    ViewThatFits(in: .horizontal) {
      line(summary, full: true)
      line(summary, full: false)
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1).padding(.horizontal, 16)
  }

  private func line(_ summary: InboxSummary, full: Bool) -> some View {
    HStack(spacing: 8) {
      StatusSegment(text: String(localized: "\(summary.unread) unread"), color: .primary, bold: true, help: String(localized: "Show the unread notifications")) { app.focus(InboxFocus.unread) }
      Dot(); StatusSegment(text: Format.notifications(summary.total), help: String(localized: "Show all notifications")) { app.focus(InboxFocus.all) }
      if summary.reviewRequested > 0 { Dot(); StatusSegment(text: String(localized: "\(summary.reviewRequested) review requested"), color: Theme.running, help: String(localized: "Go to the unread review request")) { app.focus(InboxFocus.reviewRequested) } }
      if summary.ciFailures > 0 { Dot(); StatusSegment(text: String(localized: "\(summary.ciFailures) CI failures"), color: Theme.failing, help: String(localized: "Go to the unread CI failure")) { app.focus(InboxFocus.ciFailures) } }
      if full, github.inboxRefreshed != nil { Dot(); StatusSegment(text: Format.refreshed(github.inboxRefreshed), help: String(localized: "Refresh now")) { Task { await github.refreshAll() } } }
    }
    .fixedSize()
  }
}

struct InboxFilterBar: View {
  let github: GitHubModel
  @Bindable var pages: PageState
  @Binding var tab: InboxTab

  // The two buttons keep their words while the row fits, so the filters beside them are not cut.
  var body: some View {
    ViewThatFits(in: .horizontal) {
      row(words: true)
      row(words: false)
    }
  }

  private func row(words: Bool) -> some View {
    GlassEffectContainer(spacing: 8) {
      HStack(spacing: 8) {
        Picker("Show", selection: $tab) {
          Text("Unread \(github.unreadCount)").tag(InboxTab.unread)
          Text("All").tag(InboxTab.all)
          Text("Participating").tag(InboxTab.participating)
        }
        .pickerStyle(.segmented).labelsHidden().fixedSize()
        FilterMenu(title: String(localized: "Reason"), values: Array(Set(github.listedInbox(pages).map(\.reason))).sorted(), selection: $pages.notificationView.reasons, allWord: String(localized: "Any"), name: { $0.isEmpty ? String(localized: "Other") : reasonText($0).prefix(1).uppercased() + reasonText($0).dropFirst() })
        FilterMenu(title: String(localized: "Repository"), values: Array(Set(github.listedInbox(pages).map(\.repo))).sorted(), selection: $pages.notificationView.repos, name: { $0.split(separator: "/").last.map(String.init) ?? $0 })
        // What Settings leaves out stays one click away.
        if github.hiddenThreadCount > 0 || pages.showHiddenThreads {
          Toggle("Show hidden (\(github.hiddenThreadCount))", isOn: $pages.showHiddenThreads).toggleStyle(.button).buttonStyle(.glass)
        }
        Spacer()
        // For the messages the API does not carry.
        Button { if let url = URL(string: "https://\(github.host)/notifications") { NSWorkspace.shared.open(url) } } label: { Label("Open on GitHub", systemImage: "arrow.up.forward.square") }
          .labelStyle(ButtonWords(shown: words)).buttonStyle(.glass).help("Open the inbox on \(github.host)")
        Button { Task { await github.markDone(github.threads(tab, on: pages).map(\.id)) } } label: { Label("Mark all done", systemImage: "checkmark") }
          .labelStyle(ButtonWords(shown: words)).buttonStyle(.glass).help("Mark all done").disabled(github.threads(tab, on: pages).isEmpty)
      }
      .padding(.horizontal, 12).padding(.vertical, 8)
    }
  }
}

private struct ButtonWords: LabelStyle {
  let shown: Bool

  func makeBody(configuration: Configuration) -> some View {
    HStack(spacing: 4) {
      configuration.icon
      if shown { configuration.title }
    }
  }
}
