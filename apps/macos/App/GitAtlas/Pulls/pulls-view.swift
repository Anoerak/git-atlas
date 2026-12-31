import GitAtlasKit
import SwiftUI

// The pull requests of one sidebar item: filters on top, the table, and the selected pull request in the inspector.
struct PullsView: View {
  @Environment(AppModel.self) private var app
  let scope: PullsScope
  @AppStorage("showPullDetails", store: AppDefaults.store) private var inspecting = true
  @State private var searching = false

  var body: some View {
    let github = app.github
    @Bindable var pages = app.pages
    GitHubGate {
      BottomPanel(isOpen: pages.pullPanelOpen && github.pull(url: pages.selectedPull) != nil, key: StoreKey.pullPanelHeight, standard: 520) {
        VStack(spacing: 0) {
          PullsFilterBar(github: github, pages: pages)
          if let problem = github.pullsError ?? github.pullsNote {
            Note(text: problem, isError: github.pullsError != nil)
              .overlay(alignment: .trailing) {
                if github.needsSSO { Button("Authorize token for SSO…") { NSWorkspace.shared.open(github.ssoURL) }.buttonStyle(.link).padding(.trailing, 12) }
              }
          }
          PullsTable(github: github, scope: scope)
        }
      } panel: {
        if let pr = github.pull(url: pages.selectedPull) { PullPanel(github: github, repo: pr.repo, number: pr.number) }
      }
      .onChange(of: pages.selectedPull) {
        pages.openPullFile = nil
        pages.pullPanelOpen = true
      }
      .inspector(isPresented: $inspecting) { inspector(github).lookBackground(.surface).inspectorColumnWidth(min: 300, ideal: 340, max: 480) }
      .searchable(text: $pages.pullsFilter, isPresented: $searching, placement: .toolbar, prompt: "Filter by title or number")
      // The Find command of the menu bar puts the cursor in the field.
      .onChange(of: app.findRequest) { searching = true }
      .toolbar {
        ToolbarItem(placement: .primaryAction) { AccountMenu() }
        ToolbarItem(placement: .primaryAction) {
          Button { pages.pullPanelOpen.toggle() } label: { Label("Conversation", systemImage: "rectangle.bottomhalf.inset.filled") }.help("Show or hide the conversation panel")
        }
        ToolbarItem(placement: .primaryAction) {
          Button { inspecting.toggle() } label: { Label("Details", systemImage: "sidebar.trailing") }.help("Show or hide the pull request details")
        }
      }
    }
  }

  @ViewBuilder private func inspector(_ github: GitHubModel) -> some View {
    if let pr = github.pull(url: app.pages.selectedPull) {
      PullDetailContent(github: github, repo: pr.repo, number: pr.number, fallback: pr, opensFiles: true) {}
        .id(pr.url)
        .task(id: pr.url) { await github.loadDetail(repo: pr.repo, number: pr.number) }
    } else {
      Text("Select a pull request to see its reviewers and checks.").foregroundStyle(Theme.muted).padding(14).frame(maxHeight: .infinity, alignment: .top)
    }
  }
}

struct Note: View {
  let text: String
  let isError: Bool

  var body: some View {
    Text(text).foregroundStyle(isError ? Theme.failing : Theme.running).lineLimit(2)
      .padding(.horizontal, 12).padding(.vertical, 6).frame(maxWidth: .infinity, alignment: .leading).background(Theme.bar)
  }
}

// What the toolbar says about the pull requests: counts first, then what is wrong, then how fresh it is. Each count goes to its pull requests.
struct PullsStatusLine: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  // The toolbar's buttons need the room, so the line leaves out the last refresh and the host.
  var short = false

  var body: some View {
    let summary = github.summary
    ViewThatFits(in: .horizontal) {
      if !short { line(summary, full: true) }
      line(summary, full: false)
    }
    .font(.system(size: 12)).foregroundStyle(.secondary).lineLimit(1).padding(.horizontal, 16)
  }

  private func line(_ summary: PullsSummary, full: Bool) -> some View {
    HStack(spacing: 8) {
      StatusSegment(text: String(localized: "\(summary.open) open"), color: .primary, bold: true, help: String(localized: "Show all open pull requests")) { app.focus(PullFocus.open) }
      if summary.needYou > 0 { Dot(); StatusSegment(text: String(localized: "\(summary.needYou) need you"), color: Theme.running, help: String(localized: "Go to the pull requests that need you")) { app.focus(PullFocus.needYou) } }
      if summary.failing > 0 { Dot(); StatusSegment(text: String(localized: "\(summary.failing) of yours are failing"), color: Theme.failing, help: String(localized: "Go to your failing pull request")) { app.focus(PullFocus.failing) } }
      if summary.changesRequested > 0 { Dot(); StatusSegment(text: String(localized: "\(summary.changesRequested) have changes requested"), color: Theme.running, help: String(localized: "Go to the pull request with changes requested")) { app.focus(PullFocus.changesRequested) } }
      if full, github.pullsRefreshed != nil { Dot(); StatusSegment(text: Format.refreshed(github.pullsRefreshed), help: String(localized: "Refresh now")) { Task { await github.refreshAll() } } }
      if full { Dot(); Text(github.host) }
    }
    .fixedSize()
  }
}
