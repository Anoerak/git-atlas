import GitAtlasKit
import SwiftUI

struct GraphTable: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let graph: GraphData
  private let geometry = LaneGeometry()
  @State private var dropTarget: String?

  @AppStorage(StoreKey.collapseRuns, store: AppDefaults.store) private var collapseRuns = false
  @AppStorage(StoreKey.runLength, store: AppDefaults.store) private var runLength = 2
  @AppStorage(StoreKey.dateHeadings, store: AppDefaults.store) private var dateHeadings = false

  private var rows: [GraphRow] { graph.rows }

  // The commits, with runs of plain ones folded and date headings in between when those options are on.
  private var listRows: [ListRow] {
    buildListRows(rows, view: ViewOptions(collapseRuns: collapseRuns, runLength: runLength, separators: dateHeadings),
                  context: ListContext(now: AppClock.now, selected: repo.selectedHash, headHash: graph.headHash, pinned: Set(repo.pins.map(\.hash)), expanded: repo.expandedRuns))
  }

  // GITATLAS_DROP=<hash prefix> shows the drag hint on that commit without a drag, to capture it.
  private var forcedDrop: String? {
    #if DEBUG
    guard let prefix = ProcessInfo.processInfo.environment["GITATLAS_DROP"] else { return nil }
    return graph.rows.first { $0.hash.hasPrefix(prefix) }?.hash
    #else
    nil
    #endif
  }

  // GITATLAS_CARD=<hash prefix> raises that commit's card without a hover, to capture it.
  private var forcedCard: String? {
    #if DEBUG
    guard let prefix = ProcessInfo.processInfo.environment["GITATLAS_CARD"] else { return nil }
    return graph.rows.first { $0.hash.hasPrefix(prefix) }?.hash
    #else
    nil
    #endif
  }

  var body: some View {
    ScrollViewReader { proxy in table(proxy) }
  }

  private func table(_ proxy: ScrollViewProxy) -> some View {
    ScrollView {
      LazyVStack(spacing: 0) {
        ForEach(listRows) { item in
          switch item {
          case .commit(let row):
            GraphRowView(repo: repo, row: row, laneCount: graph.laneCount, selected: row.hash == repo.selectedHash, geometry: geometry, focus: repo.focus)
              .id(row.hash)
              .accessibilityElement(children: .ignore)
              .accessibilityLabel(row.hash == wipHash ? "Uncommitted changes" : "\(row.subject), \(row.authorName), \(Format.ago(row.authorTime)), \(row.hash.prefix(7))")
              .accessibilityAddTraits(.isButton)
              .accessibilityAddTraits(row.hash == repo.selectedHash ? .isSelected : [])
              .accessibilityAction { choose(row) }
              .onTapGesture { if NSEvent.modifierFlags.contains(.option), row.hash != wipHash { repo.selectForCompare(row.hash) } else { choose(row) } }
              .hoverCard(active: row.hash != wipHash, show: row.hash == forcedCard) { CommitCardView(repo: repo, hash: row.hash, avatar: row.avatar) }
              .contextMenu { if row.hash != wipHash { CommitMenu(repo: repo, row: row) } }
              .background(dropTarget == row.hash ? Theme.accent.opacity(0.16) : repo.pendingCompare == row.hash ? Theme.accent.opacity(0.10) : Color.clear)
              .overlay(alignment: .trailing) {
                if dropTarget == row.hash || forcedDrop == row.hash, let hint = repo.branchDragHint(over: row.hash) { DragHintChip(hint: hint) }
              }
              .onDrop(of: [.text], delegate: BranchDropDelegate(repo: repo, row: row, target: $dropTarget))
          case .run(let id, let rows):
            RunRowView(repo: repo, rows: rows, id: id, laneCount: graph.laneCount, geometry: geometry, focus: repo.focus)
          case .sep(let label, let count, let segments):
            SeparatorRowView(label: label, count: count, segments: segments, template: rows[0], laneCount: graph.laneCount, geometry: geometry, focus: repo.focus)
          }
        }
        if graph.hasMore {
          Button("Show more commits") { Task { await repo.showMore() } }.buttonStyle(.glass).padding(12)
        }
      }
    }
    .safeAreaInset(edge: .top, spacing: 0) { header }
    .safeAreaInset(edge: .bottom, spacing: 0) { VStack(spacing: 0) { compareBar; focusBar } }
    .focusable().focusEffectDisabled()
    .onKeyPress("p") { pinSelected() }
    .onKeyPress(.escape) {
      guard repo.focus != nil else { return .ignored }
      repo.clearFocus()
      return .handled
    }
    .onChange(of: graph) { _, _ in repo.refocus() }
    .onChange(of: repo.refs) { _, _ in repo.refocus() }
    .onKeyPress(.downArrow) { move(1) }
    .onKeyPress(.upArrow) { move(-1) }
    .onChange(of: repo.revealHash) { _, _ in scrollToRevealed(proxy) }
    .onAppear { scrollToRevealed(proxy) }
  }

  // The side panel asks for a commit; the list needs a moment to lay out when the graph has only just appeared.
  private func scrollToRevealed(_ proxy: ScrollViewProxy) {
    guard let hash = repo.revealHash else { return }
    Task {
      try? await Task.sleep(for: .milliseconds(80))
      withAnimation { proxy.scrollTo(hash, anchor: .center) }
      repo.revealHash = nil
    }
  }

  // P pins or unpins the selected commit, as in the extension.
  private func pinSelected() -> KeyPress.Result {
    guard let hash = repo.selectedHash, hash != wipHash, let row = rows.first(where: { $0.hash == hash }) else { return .ignored }
    Task { await repo.setPinned(hash, subject: row.subject, pinned: !repo.isPinned(hash)) }
    return .handled
  }

  // A commit is picked for compare: one line says so until a second one is chosen.
  @ViewBuilder private var compareBar: some View {
    if let pending = repo.pendingCompare {
      HStack(spacing: 6) {
        Image(systemName: "arrow.left.arrow.right").font(.system(size: 11)).foregroundStyle(Theme.secondary)
        Text("\(shortHash(pending)) is selected for compare. Right-click another commit and choose Compare ·").font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1)
        Button("Clear selection") { repo.clearCompareSelection() }.buttonStyle(.link).font(Theme.small)
        Spacer(minLength: 0)
      }
      .padding(.horizontal, 12).frame(height: 28)
      .background(.bar)
      .accessibilityElement(children: .combine)
    }
  }

  // While a branch is kept in focus, one line under the list says how much of the history it lights up.
  @ViewBuilder private var focusBar: some View {
    if let focus = repo.focus {
      HStack(spacing: 6) {
        Image(systemName: "scope").font(.system(size: 11)).foregroundStyle(Theme.secondary)
        Text(focus.text + " ·").font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1)
        Button("Clear focus") { repo.clearFocus() }.buttonStyle(.link).font(Theme.small).help("Show every commit again (Esc)")
        Spacer(minLength: 0)
      }
      .padding(.horizontal, 12).frame(height: 28)
      .background(.bar)
      .accessibilityElement(children: .combine)
    }
  }

  private var header: some View {
    HStack(spacing: 8) {
      Text("Graph and subject").frame(maxWidth: .infinity, alignment: .leading)
      Color.clear.frame(width: GraphColumns.avatar)
      Text("Author").frame(width: GraphColumns.author, alignment: .leading)
      Text("Commit").frame(width: GraphColumns.hash, alignment: .leading)
      Text("Date").frame(width: GraphColumns.date, alignment: .trailing)
    }
    .font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(Theme.muted)
    .padding(.horizontal, 12).frame(height: 26)
    .background(.bar)
  }

  // The uncommitted row opens the Changes view; any other row shows its details.
  private func choose(_ row: GraphRow) {
    if row.hash == wipHash {
      app.section = .changes
    } else {
      Task { await repo.select(row.hash) }
    }
  }

  private func move(_ step: Int) -> KeyPress.Result {
    let commits = rows.filter { $0.hash != wipHash }
    guard let index = commits.firstIndex(where: { $0.hash == repo.selectedHash }), commits.indices.contains(index + step) else { return .handled }
    Task { await repo.select(commits[index + step].hash) }
    return .handled
  }
}
