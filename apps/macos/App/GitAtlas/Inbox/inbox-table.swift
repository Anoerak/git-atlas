import AppKit
import GitAtlasKit
import SwiftUI

// One row per thread. Unread is the only emphasis: a blue dot and a bolder subject. The All tab is grouped by day with collapsible groups.
// The columns can be dragged, resized and hidden from the header, and every column title sorts.
struct InboxTable: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let tab: InboxTab
  @AppStorage("inboxColumns", store: AppDefaults.store) private var columns: TableColumnCustomization<InboxRow>
  @AppStorage("inboxSortKey", store: AppDefaults.store) private var sortName = InboxSort.updated.rawValue
  @AppStorage("inboxSortAscending", store: AppDefaults.store) private var ascending = false
  @AppStorage(StoreKey.collapsedInboxGroups, store: AppDefaults.store) private var collapsedText = ""

  private var sortOrder: [KeyPathComparator<InboxRow>] { [(InboxSort(rawValue: sortName) ?? .updated).comparator(ascending: ascending), KeyPathComparator(\InboxRow.updated, order: .reverse)] }

  var body: some View {
    let items = github.threads(tab, on: app.pages)
    let labels = repoLabels(github.inbox.map(\.repo))
    let flat = items.map { InboxRow.thread($0, labels: labels, reason: github.reasonLabel($0)) }.sorted(using: sortOrder)
    let sections = tab == .all ? groups(flat) : []
    let lookup = Dictionary(flat.map { ($0.id, $0) }, uniquingKeysWith: { first, _ in first })
    Table(of: InboxRow.self, selection: selection(lookup), sortOrder: sortBinding, columnCustomization: $columns) {
      TableColumn("Unread", value: \.unreadRank) { row in
        if let item = row.item { Circle().rowInk(Theme.accent, onSelection: 1).opacity(item.unread ? 1 : 0).frame(width: 8, height: 8) }
      }
      .width(min: 56, ideal: 64, max: 90).customizationID("unread").disabledCustomizationBehavior(.reorder)
      TableColumn("Type", value: \.type) { row in
        if let item = row.item { Image(systemName: icon(item.subjectType)).rowInk(Theme.muted) }
      }
      .width(min: 40, ideal: 48, max: 80).customizationID("type")
      TableColumn("Repository", value: \.repoLabel) { row in
        if !row.isGroup { Text(row.repoLabel).rowInk(Theme.dim).lineLimit(1) }
      }
      .width(min: 70, ideal: 120).customizationID("repository")
      TableColumn("Subject", value: \.subject) { row in
        if row.isGroup { GroupTitle(title: row.subject, count: row.count) }
        else if let item = row.item { Text(item.title).fontWeight(item.unread ? .semibold : .regular).rowInk(item.unread ? Theme.strong : Theme.text).lineLimit(1) }
      }
      .width(min: 160, ideal: 420).customizationID("subject")
      TableColumn("Reason", value: \.reason) { row in
        if row.item != nil { ReasonPill(text: row.reason) }
      }
      .width(min: 100, ideal: 140).customizationID("reason")
      TableColumn("Updated", value: \.updated) { row in
        if let item = row.item { Text(Format.age(item.updatedAt)).rowInk(Theme.faint) }
      }
      .width(min: 80, ideal: 88).alignment(.trailing).customizationID("updated")
    } rows: {
      if tab == .all {
        ForEach(sections, id: \.heading.id) { section in
          DisclosureTableRow(section.heading, isExpanded: expanded(section.heading.subject)) {
            ForEach(section.rows) { TableRow($0) }
          }
        }
      } else {
        ForEach(flat) { TableRow($0) }
      }
    }
    .alternatingRowBackgrounds(.disabled)
    .onKeyPress("d") { finishSelected(mute: false) }
    .onKeyPress("m") { finishSelected(mute: true) }
    .background(TableReveal(row: displayRow(of: app.pages.selectedThread, flat: flat, sections: sections), key: "\(app.pages.selectedThread ?? "")#\(app.pages.revealTick)"))
    .contextMenu(forSelectionType: String.self) { ids in
      if let item = ids.compactMap({ lookup[$0]?.item }).first { ThreadMenu(github: github, item: item) }
    } primaryAction: { ids in
      if let item = ids.compactMap({ lookup[$0]?.item }).first { github.open(item) }
    }
    .safeAreaInset(edge: .bottom, spacing: 0) {
      if !items.isEmpty {
        Text("Done items leave the list and come back only when something new happens. Muted threads stay out of the notch and out of notifications.")
          .font(Theme.small).foregroundStyle(Theme.muted).padding(.horizontal, 12).padding(.vertical, 8).frame(maxWidth: .infinity, alignment: .leading).background(Theme.bar)
      }
    }
    .overlay { if items.isEmpty { empty } }
  }

  private func finishSelected(mute: Bool) -> KeyPress.Result {
    guard let id = app.pages.selectedThread, github.thread(id: id) != nil else { return .ignored }
    Task { await github.markDone([id], mute: mute) }
    return .handled
  }

  @ViewBuilder private var empty: some View {
    if !github.inboxLoaded {
      HStack(spacing: 8) { ProgressView().controlSize(.small); Text("Reading your notifications…") }.foregroundStyle(.secondary)
    } else {
      Text(tab == .unread && !app.pages.notificationView.isFiltering && app.pages.inboxFilter.isEmpty ? "Nothing unread." : "No notification matches the filters.").foregroundStyle(.secondary)
    }
  }

  private struct Section { let heading: InboxRow; let rows: [InboxRow] }

  private func groups(_ rows: [InboxRow]) -> [Section] {
    InboxRow.buckets.compactMap { title in
      let inGroup = rows.filter { InboxRow.bucket(of: $0.updated, now: AppClock.now) == title }
      return inGroup.isEmpty ? nil : Section(heading: .heading(title, count: inGroup.count), rows: inGroup)
    }
  }

  private func displayRow(of id: String?, flat: [InboxRow], sections: [Section]) -> Int? {
    guard let id else { return nil }
    guard tab == .all else { return flat.firstIndex { $0.id == id } }
    var index = 0
    for section in sections {
      index += 1
      if collapsed.contains(section.heading.subject) { continue }
      if let offset = section.rows.firstIndex(where: { $0.id == id }) { return index + offset }
      index += section.rows.count
    }
    return nil
  }

  private func selection(_ lookup: [String: InboxRow]) -> Binding<String?> {
    Binding(
      get: { app.pages.selectedThread.flatMap { lookup[$0] }?.id },
      set: { id in
        guard let item = id.flatMap({ lookup[$0] })?.item else { return }
        app.pages.selectedThread = item.id
        if item.subjectType == "PullRequest", let number = item.number { Task { await github.loadDetail(repo: item.repo, number: number) } }
      })
  }

  private var sortBinding: Binding<[KeyPathComparator<InboxRow>]> {
    Binding(
      get: { sortOrder },
      set: { order in
        guard let first = order.first, let key = InboxSort(first) else { return }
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

// What a right click on a notification offers, in addition to the buttons of the inspector.
private struct ThreadMenu: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let item: GithubNotification

  var body: some View {
    Button("Open on GitHub") { github.open(item) }
    Divider()
    Button("Done") { Task { await github.markDone([item.id]) } }
    Button("Mute") { Task { await github.markDone([item.id], mute: true) } }
    Divider()
    Button("Copy Link") {
      NSPasteboard.general.clearContents()
      NSPasteboard.general.setString(item.webUrl, forType: .string)
    }
    Button("Only This Repository") { app.pages.notificationView.repos = [item.repo] }
  }
}

func icon(_ subjectType: String) -> String {
  switch subjectType {
  case "PullRequest": "arrow.triangle.pull"
  case "Issue": "exclamationmark.triangle"
  case "CheckSuite": "play"
  case "Commit": "smallcircle.filled.circle"
  case "Release": "tag"
  case "Discussion": "bubble.left.and.bubble.right"
  default: "bell"
  }
}
