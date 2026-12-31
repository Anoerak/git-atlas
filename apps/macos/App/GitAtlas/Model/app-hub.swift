import AppKit
import GitAtlasKit
import Observation

// What the whole app shares, and its windows. Each window has an AppModel of its own: its repositories, the one in front and the
// view of it.
@Observable
final class AppHub {
  let github = GitHubModel()
  let activity = ActivityCenter()
  let snapshots = SnapshotWriter()
  let updates = Updates()
  private(set) var windows: [AppModel] = []
  // The window the user was last in: the menus, the notch and the menu bar item act on it. There is always one.
  private(set) var front: AppModel!
  // Set by a window, so that the others can be opened and a closed one brought back.
  @ObservationIgnored var openWindow: ((UUID) -> Void)?
  @ObservationIgnored var quitting = false
  @ObservationIgnored private(set) var started = false
  // Debug builds can name the repositories in GITATLAS_REPOS (colon separated), which are then not remembered.
  @ObservationIgnored private var persists = true
  @ObservationIgnored private var ready = false
  // A window on its way out is still drawn once more and must not come back.
  @ObservationIgnored private var forgotten: Set<UUID> = []
  #if DEBUG
  @ObservationIgnored var launchOptionsApplied = false
  #endif

  var repos: [RepoModel] { windows.flatMap(\.repos) }

  init() {
    var layouts = WindowLayout.saved(in: AppDefaults.store)
    #if DEBUG
    if let named = ProcessInfo.processInfo.environment["GITATLAS_REPOS"] {
      layouts = [WindowLayout(paths: named.split(separator: ":").map(String.init))]
      persists = false
    }
    #endif
    layouts = WindowLayout.usable(layouts) { FileManager.default.fileExists(atPath: $0) }
    github.repoPaths = { [weak self] in self?.repos.map(\.path) ?? [] }
    github.pageStates = { [weak self] in self?.windows.map(\.pages) ?? [] }
    windows = (layouts.isEmpty ? [WindowLayout()] : layouts).map { AppModel(hub: self, layout: $0) }
    front = windows[0]
    ready = true
    activity.attach(self)
    snapshots.attach(self)
  }

  func save() {
    guard ready, persists else { return }
    WindowLayout.save(windows.map(\.layout), in: AppDefaults.store)
  }

  // MARK: Windows

  // What a window that SwiftUI opens by itself shows: one that is not on screen, else a new one.
  var unshown: UUID { windows.first { $0.window == nil }?.id ?? UUID() }

  func adopt(_ id: UUID) {
    guard !forgotten.contains(id), !windows.contains(where: { $0.id == id }) else { return }
    windows.append(AppModel(hub: self, id: id))
  }

  // The windows saved from last time, once the first one is up.
  func openSaved(besides first: AppModel) {
    guard !started else { return }
    started = true
    for model in windows where model !== first && model.window == nil { openWindow?(model.id) }
  }

  // With no window on screen, the one closed last comes back with its repositories.
  func newWindow() {
    NSApp.activate()
    if windows.allSatisfy({ $0.window == nil }) { return front.showWindow() }
    let model = AppModel(hub: self)
    windows.append(model)
    front = model
    openWindow?(model.id)
  }

  // The menu's check says its answer in a window, so there has to be one.
  func checkForUpdates() {
    NSApp.activate()
    if windows.allSatisfy({ $0.window == nil }) { front.showWindow() }
    Task { await updates.check(asked: true) }
  }

  func shown(_ model: AppModel, in window: NSWindow) {
    guard windows.contains(where: { $0 === model }) else { return }
    model.window = window
    if window.isMainWindow, front !== model { front = model }
  }

  func closed(_ model: AppModel) {
    model.window = nil
    let others = windows.filter { $0 !== model && $0.window != nil }
    guard WindowLayout.forgetsClosedWindow(quitting: quitting, others: others.count) else { return }
    for repo in model.repos { repo.stop() }
    forgotten.insert(model.id)
    windows.removeAll { $0 === model }
    if front === model { front = others.first }
    save()
  }

  // MARK: Repositories

  func window(with path: String) -> AppModel? { windows.first { window in window.repos.contains { $0.path == path } } }

  // Brings a repository up in the window that has it, which becomes the one in front.
  @discardableResult
  func select(_ path: String) -> AppModel? {
    guard let model = window(with: path) else { return nil }
    model.selectedPath = path
    front = model
    return model
  }

  // The next repository of any window, for the notch, whose list holds them all.
  func stepRepository(_ step: Int) {
    let all = repos
    guard all.count > 1 else { return }
    let index = all.firstIndex { $0.path == front.selectedPath } ?? 0
    select(all[(index + step + all.count) % all.count].path)
  }

  func remove(_ repo: RepoModel) { window(with: repo.path)?.remove(repo) }

  func fetchAll() async {
    for repo in repos { await repo.fetch() }
  }
}
