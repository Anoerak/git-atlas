import GitAtlasKit
import SwiftUI

// PR Overview in the notch: review requests first, then your own pull requests. Drafts and old ones stay in the window.
struct NotchPullsTab: View {
  let controller: NotchController
  @Environment(AppModel.self) private var app

  private var groups: [(title: String, prs: [PullRequest])] {
    let sections = app.github.sections
    return [(String(localized: "Waiting for my review"), sections?[.review]?.prs ?? []), (String(localized: "My pull requests"), sections?[.mine]?.prs ?? [])].filter { !$0.1.isEmpty }.map { ($0.0, $0.1) }
  }

  private var urls: [String] { groups.flatMap { $0.prs.map(\.url) } }

  var body: some View {
    ScrollView {
      LazyVStack(spacing: 0) {
        ForEach(groups, id: \.title) { group in
          NotchColumnHeader(title: group.title, count: group.prs.count) {}
          ForEach(group.prs, id: \.url) { pr in
            NotchPullRow(pr: pr, selected: app.github.selectedPull == pr.url)
              .onTapGesture(count: 2) { openInWindow(pr) }
              .onTapGesture { app.github.selectedPull = pr.url }
              .help("\(pr.repo)#\(String(pr.number))  \(pr.title)\nBy \(pr.author), \(prState(pr).short). Click to select, double click to open in the window.")
              .contextMenu { menu(for: pr) }
          }
        }
        if groups.isEmpty { Text(app.github.sections == nil ? "Reading your pull requests…" : "Nothing needs you.").foregroundStyle(Theme.secondary).padding(14) }
      }
    }
    .scrollIndicators(.never)
    .focusable().focusEffectDisabled()
    .onKeyPress(.downArrow) { move(1) }
    .onKeyPress(.upArrow) { move(-1) }
    .onKeyPress(.return) { if let pr = app.github.pull(url: app.github.selectedPull) { openInWindow(pr) }; return .handled }
  }

  @ViewBuilder private func menu(for pr: PullRequest) -> some View {
    Button("Open on GitHub") { if let url = URL(string: pr.url) { NSWorkspace.shared.open(url) } }
    Button("Open in Window") { openInWindow(pr) }
    if let path = app.github.localRepos[pr.repo.lowercased()] {
      Button("Show in Graph") { app.show(repoAt: path); controller.close(); app.showWindow() }
    }
    Divider()
    Button("Copy Link") { copyText(pr.url) }
    Button("Copy Reference") { copyText("\(pr.repo)#\(pr.number)") }
  }

  private func move(_ step: Int) -> KeyPress.Result {
    guard let index = urls.firstIndex(where: { $0 == app.github.selectedPull }) else { app.github.selectedPull = urls.first; return .handled }
    if urls.indices.contains(index + step) { app.github.selectedPull = urls[index + step] }
    return .handled
  }

  private func openInWindow(_ pr: PullRequest) {
    app.github.selectedPull = pr.url
    app.github.revealTick += 1
    app.place = .pulls(.allOpen)
    controller.close()
    app.showWindow()
  }
}

private struct NotchPullRow: View {
  let pr: PullRequest
  let selected: Bool

  var body: some View {
    let state = prState(pr)
    HStack(spacing: 8) {
      StateIcon(state: state)
      Text(verbatim: "#\(pr.number)").font(Theme.mono).foregroundStyle(Theme.muted).frame(width: 40, alignment: .leading)
      Text(pr.title).lineLimit(1).frame(maxWidth: .infinity, alignment: .leading)
      Text(pr.repo.split(separator: "/").last.map(String.init) ?? pr.repo).font(Theme.small).foregroundStyle(Theme.dim).lineLimit(1).frame(width: 84, alignment: .leading)
      PullAvatar(pr: pr)
      Text(state.short).font(Theme.small).foregroundStyle(state.tint).lineLimit(1).frame(width: 70, alignment: .leading)
      ChecksBadge(pr: pr).font(Theme.small).frame(width: 60, alignment: .leading)
      Text(Format.age(pr.updatedAt)).font(Theme.small).foregroundStyle(Theme.faint).lineLimit(1).frame(width: 64, alignment: .trailing)
    }
    .padding(.horizontal, 12).frame(height: 28)
    .background(selected ? Theme.rowSelected : .clear)
    .overlay(alignment: .leading) { if selected { Theme.accent.frame(width: 2) } }
    .contentShape(Rectangle())
  }
}
