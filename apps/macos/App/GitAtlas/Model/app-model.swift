import AppKit
import GitAtlasKit
import Observation

enum RepoSection: String, CaseIterable {
  case graph = "Graph"
  case changes = "Changes"
  case compare = "Compare"

  var title: String {
    switch self {
    case .graph: String(localized: "Graph")
    case .changes: String(localized: "Changes")
    case .compare: String(localized: "Compare")
    }
  }
}

// One window: its repositories, which one is in front, and which view of it.
@Observable
final class AppModel: Identifiable {
  let id: UUID
  @ObservationIgnored unowned let hub: AppHub
  // Nil while the window is closed.
  @ObservationIgnored weak var window: NSWindow?
  var repos: [RepoModel] = []
  var showGuide = false
  var section = RepoSection.graph
  var place = Place.git
  var github: GitHubModel { hub.github }
  var activity: ActivityCenter { hub.activity }
  var snapshots: SnapshotWriter { hub.snapshots }
  var notice: String?
  var toolbarRoom = ToolbarRoom.all
  var scanNote: String?
  let pages = PageState()
  // Counted up by the menu; the list in front opens its search field.
  var findRequest = 0
  // Set by the menu; the commit box that shows takes the keyboard and clears it.
  var wantsCommitBox = false
  var selectedPath: String? {
    didSet {
      for repo in repos { repo.isActive = repo.path == selectedPath }
      hub.save()
    }
  }

  var current: RepoModel? { repos.first { $0.path == selectedPath } }

  init(hub: AppHub, id: UUID = UUID(), layout: WindowLayout = WindowLayout()) {
    self.hub = hub
    self.id = id
    for path in layout.paths { add(path) }
    selectedPath = layout.selected ?? repos.first?.path
  }

  var layout: WindowLayout { WindowLayout(paths: repos.map(\.path), selected: selectedPath) }

  private func add(_ path: String) {
    let repo = RepoModel(path: path)
    repo.onStatus = { [weak hub] repo in hub?.activity.statusRead(repo) }
    repos.append(repo)
    Task { await repo.start() }
  }

  private func topLevel(of url: URL) async -> String? {
    let top = await GitRunner(cwd: url.path).probe(["rev-parse", "--show-toplevel"])?.trimmingCharacters(in: .whitespacesAndNewlines)
    return top?.isEmpty == false ? top : nil
  }

  // Any folder inside a repository opens that repository: in the window that has it, else in this one.
  func open(_ url: URL) async {
    guard let top = await topLevel(of: url) else {
      notice = String(localized: "\(url.lastPathComponent) is not inside a git repository.")
      return
    }
    notice = nil
    if let other = hub.window(with: top), other !== self {
      hub.select(top)
      other.showWindow()
      return
    }
    if !repos.contains(where: { $0.path == top }) { add(top) }
    selectedPath = top
  }

  func stepRepository(_ step: Int) {
    guard repos.count > 1 else { return }
    let index = repos.firstIndex { $0.path == selectedPath } ?? 0
    selectedPath = repos[(index + step + repos.count) % repos.count].path
  }

  func find() {
    if case .git = place {
      section = .graph
      current?.searchOpen = true
    } else {
      findRequest += 1
    }
  }

  func writeCommit() {
    guard current != nil else { return }
    place = .git
    section = .changes
    wantsCommitBox = true
  }

  // Where the choice to show the details of the page in front is kept, if it has any.
  var detailsKey: String? {
    switch place {
    case .git: section == .graph && current != nil ? "showCommitDetails" : nil
    case .pulls: "showPullDetails"
    case .inbox: "showThreadDetails"
    }
  }

  func toggleDetails() {
    guard let key = detailsKey else { return }
    AppDefaults.store.set(!(AppDefaults.store.object(forKey: key) as? Bool ?? true), forKey: key)
  }

  // From a pull request to the same repository's graph, in the window that has it.
  func show(repoAt path: String) {
    let model = hub.select(path) ?? self
    model.section = .graph
    model.place = .git
    if model !== self { model.showWindow() }
  }

  func remove(_ repo: RepoModel) {
    repo.stop()
    repos.removeAll { $0.path == repo.path }
    if selectedPath == repo.path { selectedPath = repos.first?.path }
    hub.save()
  }

  // Every repository found under a folder (three levels down) is added; the note under the button says how many were new.
  func chooseRepositoryFolder(announce: Bool = false) {
    let panel = NSOpenPanel()
    panel.canChooseDirectories = true
    panel.canChooseFiles = false
    panel.prompt = String(localized: "Scan")
    panel.message = String(localized: "Choose a folder that holds repositories, such as ~/Developer")
    guard panel.runModal() == .OK, let url = panel.url else { return }
    let found = findRepositories(under: url)
    let before = repos.count
    Task {
      // A scan only adds: a repository another window has stays there.
      for folder in found {
        guard let top = await topLevel(of: folder), hub.window(with: top) == nil else { continue }
        add(top)
        selectedPath = top
      }
      let added = repos.count - before
      scanNote = found.isEmpty ? String(localized: "No repository found under \(url.lastPathComponent).") : String(localized: "Found \(found.count), \(added) new.")
      // The note sits in Settings, which is not in front when the menu asked.
      if announce, let scanNote { Prompts.tell(scanNote) }
    }
  }

  func chooseRepository() {
    let panel = NSOpenPanel()
    panel.canChooseDirectories = true
    panel.canChooseFiles = false
    panel.prompt = String(localized: "Open")
    panel.message = String(localized: "Choose a git repository")
    guard panel.runModal() == .OK, let url = panel.url else { return }
    Task {
      await open(url)
      if window == nil, current != nil { showWindow() }
    }
  }
}
