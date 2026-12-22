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

  // A branch label dropped on a commit: the move dialog says what that would do. Nothing happens on the branch's own commit or the
  // uncommitted-changes row.
  private func drop(_ items: [String], on row: GraphRow) -> Bool {
    guard row.hash != wipHash, let branch = BranchDrag.branch(in: items), !repo.branchTips(at: row.hash).contains(branch) else { return false }
    Task { await repo.openMove(branch: branch, hash: row.hash) }
    return true
  }

  private func table(_ proxy: ScrollViewProxy) -> some View {
    ScrollView {
      LazyVStack(spacing: 0) {
        ForEach(listRows) { item in
          switch item {
          case .commit(let row):
            GraphRowView(repo: repo, row: row, laneCount: graph.laneCount, selected: row.hash == repo.selectedHash, geometry: geometry)
              .id(row.hash)
              .accessibilityElement(children: .ignore)
              .accessibilityLabel(row.hash == wipHash ? "Uncommitted changes" : "\(row.subject), \(row.authorName), \(Format.ago(row.authorTime)), \(row.hash.prefix(7))")
              .accessibilityAddTraits(.isButton)
              .accessibilityAddTraits(row.hash == repo.selectedHash ? .isSelected : [])
              .accessibilityAction { choose(row) }
              .onTapGesture { choose(row) }
              .hoverCard(active: row.hash != wipHash, show: row.hash == forcedCard) { CommitCardView(repo: repo, hash: row.hash, avatar: row.avatar) }
              .contextMenu { if row.hash != wipHash { CommitMenu(repo: repo, row: row) } }
              .background(dropTarget == row.hash ? Theme.accent.opacity(0.16) : Color.clear)
              .dropDestination(for: String.self) { items, _ in drop(items, on: row) } isTargeted: { over in
                if over { dropTarget = row.hash } else if dropTarget == row.hash { dropTarget = nil }
              }
          case .run(let id, let rows):
            RunRowView(repo: repo, rows: rows, id: id, laneCount: graph.laneCount, geometry: geometry)
          case .sep(let label, let count, let segments):
            SeparatorRowView(label: label, count: count, segments: segments, template: rows[0], laneCount: graph.laneCount, geometry: geometry)
          }
        }
        if graph.hasMore {
          Button("Show more commits") { Task { await repo.showMore() } }.buttonStyle(.glass).padding(12)
        }
      }
    }
    .safeAreaInset(edge: .top, spacing: 0) { header }
    .focusable().focusEffectDisabled()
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
