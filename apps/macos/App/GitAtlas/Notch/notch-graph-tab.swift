import GitAtlasKit
import SwiftUI

// The Git Atlas graph, as in the window but with less room: lanes, badges, subject, initials and age.
struct NotchGraphTab: View {
  let repo: RepoModel
  let model: NotchModel
  let controller: NotchController
  @Environment(AppModel.self) private var app
  private let geometry = LaneGeometry()

  var body: some View {
    if let graph = repo.graph {
      ScrollViewReader { proxy in
        ScrollView {
          LazyVStack(spacing: 0) {
            ForEach(graph.rows, id: \.hash) { row in
              rowView(row, graph)
                .id(row.hash)
                .onTapGesture(count: 2) { openInWindow(row) }
                .onTapGesture { choose(row) }
                .help(help(for: row))
                .contextMenu { menu(for: row) }
            }
            if graph.hasMore { Button("Show more commits") { Task { await repo.showMore() } }.buttonStyle(.glass).padding(10).help("Read the next 500 commits") }
          }
        }
        .scrollIndicators(.never)
        .onChange(of: repo.selectedHash) { _, hash in if let hash { proxy.scrollTo(hash) } }
      }
      .focusable().focusEffectDisabled()
      .onKeyPress(.downArrow) { move(1, graph) }
      .onKeyPress(.upArrow) { move(-1, graph) }
      .onKeyPress(.return) { openSelected(graph) }
    } else {
      Text(repo.failure ?? String(localized: "Reading the repository…")).foregroundStyle(Theme.secondary).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
  }

  // The expanded state hangs the lanes from the camera; the normal one is the window's row with less in it.
  @ViewBuilder private func rowView(_ row: GraphRow, _ graph: GraphData) -> some View {
    if model.expanded {
      NotchSpineRow(row: row, laneCount: graph.laneCount, selected: row.hash == repo.selectedHash, geometry: geometry, width: model.geometry.width + 2 * controller.openLayoutSide - 18)
    } else {
      GraphRowView(repo: repo, row: row, laneCount: graph.laneCount, selected: row.hash == repo.selectedHash, geometry: geometry, compact: true)
    }
  }

  private func help(for row: GraphRow) -> String {
    if row.hash == wipHash { return String(localized: "Uncommitted changes. Click to see them in the Changes tab.") }
    return String(localized: "\(row.subject)\n\(shortHash(row.hash)) by \(row.authorName), \(Format.ago(row.authorTime))\nClick to select, double click to open in the window.")
  }

  @ViewBuilder private func menu(for row: GraphRow) -> some View {
    if row.hash == wipHash {
      Button("Show Changes") { model.tab = .changes }
    } else {
      Button("Open in Window") { openInWindow(row) }
      Divider()
      CommitMenu(repo: repo, row: row)
    }
  }

  // The uncommitted row is the Changes tab.
  private func choose(_ row: GraphRow) {
    if row.hash == wipHash { model.tab = .changes } else { Task { await repo.select(row.hash) } }
  }

  private func move(_ step: Int, _ graph: GraphData) -> KeyPress.Result {
    let commits = graph.rows.filter { $0.hash != wipHash }
    guard let index = commits.firstIndex(where: { $0.hash == repo.selectedHash }) else {
      if let first = commits.first { Task { await repo.select(first.hash) } }
      return .handled
    }
    if commits.indices.contains(index + step) { Task { await repo.select(commits[index + step].hash) } }
    return .handled
  }

  private func openSelected(_ graph: GraphData) -> KeyPress.Result {
    guard let row = graph.rows.first(where: { $0.hash == repo.selectedHash }) else { return .handled }
    openInWindow(row)
    return .handled
  }

  private func openInWindow(_ row: GraphRow) {
    if row.hash == wipHash {
      app.section = .changes
    } else {
      Task { await repo.select(row.hash) }
      app.section = .graph
    }
    app.selectedPath = repo.path
    app.place = .git
    controller.close()
    app.showWindow()
  }
}
