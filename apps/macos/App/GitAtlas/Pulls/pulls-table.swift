import AppKit
import GitAtlasKit
import SwiftUI

// The pull requests in collapsible groups. The system table lets the columns be dragged, resized and hidden from the header, and every
// column title sorts. The layout, the order and the collapsed groups are remembered.
struct PullsTable: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let scope: PullsScope
  @AppStorage("pullColumns", store: AppDefaults.store) private var columns: TableColumnCustomization<PullRow>
  @AppStorage("pullSortKey", store: AppDefaults.store) private var sortName = PullSort.updated.rawValue
  @AppStorage("pullSortAscending", store: AppDefaults.store) private var ascending = false
  @AppStorage(StoreKey.collapsedPullGroups, store: AppDefaults.store) private var collapsedText = ""

  private var sortOrder: [KeyPathComparator<PullRow>] { [(PullSort(rawValue: sortName) ?? .updated).comparator(ascending: ascending)] }

  var body: some View {
    let groups = github.groups(scope, on: app.pages)
    let sections = build(groups)
    let rows = Dictionary(sections.flatMap { [$0.heading] + $0.rows }.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
    Table(of: PullRow.self, selection: selection(sections), sortOrder: sortBinding, columnCustomization: $columns) {
      TableColumn("#", value: \.number) { row in
        if let pr = row.pr, let state = row.state {
          HStack(spacing: 6) {
            StateIcon(state: state)
            Text("\(pr.number)").font(Theme.mono).rowInk(Theme.muted).frame(maxWidth: .infinity, alignment: .trailing)
          }
        }
      }
      .width(min: 84, ideal: 96, max: 140).customizationID("number").disabledCustomizationBehavior(.reorder)
      TableColumn("Title", value: \.title) { row in
        if row.isGroup { GroupTitle(title: row.title, count: row.count) } else { Text(row.title).lineLimit(1).rowInk(Theme.text) }
      }
      .width(min: 160, ideal: 420).customizationID("title")
      TableColumn("Repository", value: \.repoLabel) { row in
        if !row.isGroup { Text(row.repoLabel).rowInk(Theme.dim).lineLimit(1) }
      }
      .width(min: 70, ideal: 120).customizationID("repository")
      TableColumn("Review", value: \.stateRank) { row in
        if let pr = row.pr, let state = row.state {
          HStack(spacing: 6) {
            PullAvatar(pr: pr)
            Text(state.short).rowInk(state.tint).lineLimit(1)
          }
        }
      }
      .width(min: 90, ideal: 140).customizationID("review")
      TableColumn("Checks", value: \.checksRank) { row in
        if let pr = row.pr { ChecksBadge(pr: pr) }
      }
      .width(min: 60, ideal: 80).customizationID("checks")
      TableColumn("Updated", value: \.updated) { row in
        if let pr = row.pr { Text(Format.age(pr.updatedAt)).rowInk(Theme.faint) }
      }
      .width(min: 80, ideal: 88).alignment(.trailing).customizationID("updated")
    } rows: {
      ForEach(sections, id: \.heading.id) { section in
        DisclosureTableRow(section.heading, isExpanded: expanded(section.heading.title)) {
          ForEach(section.rows) { TableRow($0) }
        }
      }
    }
    .alternatingRowBackgrounds(.disabled)
    .background(TableReveal(row: displayRow(of: app.pages.selectedPull, in: sections), key: "\(app.pages.selectedPull ?? "")#\(app.pages.revealTick)"))
    .contextMenu(forSelectionType: String.self) { ids in
      if let pr = ids.compactMap({ rows[$0]?.pr }).first { PullMenu(github: github, pr: pr) }
    } primaryAction: { ids in
      if let url = ids.compactMap({ rows[$0]?.pr?.url }).first.flatMap(URL.init(string:)) { NSWorkspace.shared.open(url) }
    }
    .overlay { if groups.isEmpty { empty } }
  }

  @ViewBuilder private var empty: some View {
    if github.sections == nil {
      HStack(spacing: 8) { ProgressView().controlSize(.small); Text("Reading your pull requests…") }.foregroundStyle(.secondary)
    } else {
      Text(app.pages.prView.isFiltering || !app.pages.pullsFilter.isEmpty ? "No pull request matches the filters." : "Nothing here.").foregroundStyle(.secondary)
    }
  }

  private struct Section { let heading: PullRow; let rows: [PullRow] }

  private func build(_ groups: [TableGroup]) -> [Section] {
    let labels = repoLabels(github.allPulls().map(\.repo))
    return groups.map { group in
      Section(heading: .heading(group.title, count: group.prs.count), rows: group.prs.map { PullRow.pull($0, in: group.title, labels: labels) }.sorted(using: sortOrder + [KeyPathComparator(\PullRow.number, order: .reverse)]))
    }
  }

  // Where a pull request sits among the rows shown: a heading counts one, and the rows of a collapsed group none.
  private func displayRow(of url: String?, in sections: [Section]) -> Int? {
    guard let url else { return nil }
    var index = 0
    for section in sections {
      index += 1
      if collapsed.contains(section.heading.title) { continue }
      if let offset = section.rows.firstIndex(where: { $0.pr?.url == url }) { return index + offset }
      index += section.rows.count
    }
    return nil
  }

  // Only pull requests are selectable; a click on a heading leaves the selection where it was.
  private func selection(_ sections: [Section]) -> Binding<String?> {
    Binding(
      get: { sections.lazy.flatMap(\.rows).first { $0.pr?.url == app.pages.selectedPull }?.id },
      set: { id in
        guard let row = sections.lazy.flatMap(\.rows).first(where: { $0.id == id }), let pr = row.pr else { return }
        app.pages.selectedPull = pr.url
      })
  }

  private var sortBinding: Binding<[KeyPathComparator<PullRow>]> {
    Binding(
      get: { sortOrder },
      set: { order in
        guard let first = order.first, let key = PullSort(first) else { return }
        sortName = key.rawValue
        ascending = first.order == .forward
      })
  }

  private var collapsed: Set<String> { Set(collapsedText.split(separator: "\n").map(String.init)) }

  private func expanded(_ title: String) -> Binding<Bool> {
    Binding(
      get: { !collapsed.contains(title) },
      set: { open in
        var set = collapsed
        if open { set.remove(title) } else { set.insert(title) }
        collapsedText = set.sorted().joined(separator: "\n")
      })
  }
}

// What a right click on a pull request offers, in addition to the buttons of the inspector.
private struct PullMenu: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let pr: PullRequest

  var body: some View {
    Button("Open on GitHub") { if let url = URL(string: pr.url) { NSWorkspace.shared.open(url) } }
    if let path = github.localRepos[pr.repo.lowercased()] { Button("Show in Graph") { app.show(repoAt: path) } }
    Divider()
    Button("Copy Link") { copy(pr.url) }
    Button("Copy Reference") { copy("\(pr.repo)#\(pr.number)") }
    Divider()
    Button("Only This Repository") { app.pages.prView.repos = [pr.repo] }
    Button("Only This Author") { app.pages.prView.authors = [pr.author] }
  }

  private func copy(_ text: String) {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
  }
}
