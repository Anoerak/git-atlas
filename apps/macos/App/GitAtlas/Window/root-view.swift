import SwiftUI

// A standard split view, so the system draws the Liquid Glass sidebar, toolbar and inspector.
struct RootView: View {
  @Environment(AppModel.self) private var app
  @Environment(\.openWindow) private var openWindow
  @AppStorage(StoreKey.appearance, store: AppDefaults.store) private var appearance = Appearance.system.rawValue

  var body: some View {
    NavigationSplitView {
      Sidebar().navigationSplitViewColumnWidth(min: 200, ideal: 224, max: 300)
    } detail: {
      detail
        .font(Theme.base)
        .foregroundStyle(Theme.text)
        .navigationTitle(title)
        .toolbar(removing: .title)
        .onGeometryChange(for: ToolbarRoom.self) { ToolbarRoom(width: $0.size.width) } action: { app.toolbarRoom = $0 }
        .toolbar {
          ToolbarItem(placement: .principal) { statusLine }
        }
    }
    .onAppear {
      app.openMainWindow = { openWindow(id: "main") }
      showGuideOnFirstRun()
    }
    .sheet(isPresented: Binding(get: { app.showGuide }, set: { app.showGuide = $0 })) { WelcomeGuide() }
    .frame(minWidth: 1100, idealWidth: 1340, minHeight: 560, idealHeight: 800)
    .preferredColorScheme((Appearance(rawValue: appearance) ?? .system).scheme)
  }

  // Once, on the first run; a debug run with launch options skips it unless GITATLAS_GUIDE is set.
  private func showGuideOnFirstRun() {
    #if DEBUG
    let environment = ProcessInfo.processInfo.environment
    if environment.keys.contains(where: { $0.hasPrefix("GITATLAS_") }) {
      app.showGuide = environment["GITATLAS_GUIDE"] != nil
      return
    }
    #endif
    if !AppDefaults.store.bool(forKey: StoreKey.guideSeen) { app.showGuide = true }
  }

  private var title: String {
    switch app.place {
    case .git: app.current?.name ?? "Git Atlas"
    case .pulls: String(localized: "Pull requests")
    case .inbox: String(localized: "Inbox")
    }
  }

  @ViewBuilder
  private var statusLine: some View {
    switch app.place {
    case .git: if let repo = app.current { StatusLine(repo: repo, short: app.toolbarRoom.shortStatus) }
    case .pulls: if app.github.isSignedIn { PullsStatusLine(github: app.github, short: !app.toolbarRoom.words) }
    case .inbox: if app.github.isSignedIn { InboxStatusLine(github: app.github) }
    }
  }

  @ViewBuilder
  private var detail: some View {
    switch app.place {
    case .pulls(let scope): PullsView(scope: scope)
    case .inbox(let tab): InboxView(tab: tab)
    case .git:
      if let repo = app.current {
        BottomPanel(isOpen: repo.diffTarget != nil) {
          switch app.section {
          case .graph: GraphView(repo: repo)
          case .changes: ChangesView(repo: repo)
          case .compare: CompareView(repo: repo)
          }
        } panel: {
          DiffPanel(repo: repo)
        }
        .sheet(isPresented: Binding(get: { repo.reflogDialog != nil }, set: { if !$0 { repo.reflogDialog = nil } })) { ReflogDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.healthDialog != nil }, set: { if !$0 { repo.healthDialog = nil } })) { HealthDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.lostDialog != nil }, set: { if !$0 { repo.closeLost() } })) { LostFoundDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.rebaseDialog != nil }, set: { if !$0 { repo.closeRebase() } })) { RebaseDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.notesDialog != nil }, set: { if !$0 { repo.closeNotes() } })) { NotesDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.whereDialog != nil }, set: { if !$0 { repo.closeWhere() } })) { WhereDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.moveDialog != nil }, set: { if !$0 { repo.closeMove() } })) { MoveDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.pickDialog != nil }, set: { if !$0 { repo.closePick() } })) { PickDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.mergeDialog != nil }, set: { if !$0 { repo.closeMerge() } })) { MergeDialogView(repo: repo) }
        .sheet(isPresented: Binding(get: { repo.openPullDialog != nil }, set: { if !$0 { repo.closeOpenPull() } })) { OpenPullDialogView(repo: repo) }
      } else {
        EmptyState()
      }
    }
  }
}
