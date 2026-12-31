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

// The repositories that are open, which one is in front, and which view of it.
@Observable
final class AppModel {
  var repos: [RepoModel] = []
  var showGuide = false
  var section = RepoSection.graph
  var place = Place.git
  let github = GitHubModel()
  let activity = ActivityCenter()
  let snapshots = SnapshotWriter()
  var notice: String?
  var toolbarRoom = ToolbarRoom.all
  var scanNote: String?
  // Counted up by the menu; the list in front opens its search field.
  var findRequest = 0
  // Set by the menu; the commit box that shows takes the keyboard and clears it.
  var wantsCommitBox = false
  // Set by the window, so a click in the notch or the menu bar can open it again after it was closed.
  @ObservationIgnored var openMainWindow: (() -> Void)?
  var selectedPath: String? {
    didSet {
      for repo in repos { repo.isActive = repo.path == selectedPath }
      if persists { AppDefaults.store.set(selectedPath, forKey: Keys.selected) }
    }
  }

  private enum Keys {
    static let repositories = "repositories"
    static let selected = "selectedRepository"
  }

  // Debug builds can name the repositories in GITATLAS_REPOS (colon separated), which are then not remembered.
  @ObservationIgnored private var persists = true

  var current: RepoModel? { repos.first { $0.path == selectedPath } }

  init() {
    var paths = AppDefaults.store.stringArray(forKey: Keys.repositories) ?? []
    var chosen = AppDefaults.store.string(forKey: Keys.selected)
    #if DEBUG
    if let named = ProcessInfo.processInfo.environment["GITATLAS_REPOS"] {
      paths = named.split(separator: ":").map(String.init)
      chosen = paths.first
      persists = false
    }
    #endif
    for path in paths where FileManager.default.fileExists(atPath: path) { add(path) }
    selectedPath = repos.contains { $0.path == chosen } ? chosen : repos.first?.path
    github.repoPaths = { [weak self] in self?.repos.map(\.path) ?? [] }
    activity.attach(self)
    snapshots.attach(self)
  }

  private func add(_ path: String) {
    let repo = RepoModel(path: path)
    repo.onStatus = { [weak self] repo in self?.activity.statusRead(repo) }
    repos.append(repo)
    Task { await repo.start() }
  }

  private func save() {
    if persists { AppDefaults.store.set(repos.map(\.path), forKey: Keys.repositories) }
  }

  // Any folder inside a repository opens that repository.
  func open(_ url: URL) async {
    let git = GitRunner(cwd: url.path)
    guard let top = await git.probe(["rev-parse", "--show-toplevel"])?.trimmingCharacters(in: .whitespacesAndNewlines), !top.isEmpty else {
      notice = String(localized: "\(url.lastPathComponent) is not inside a git repository.")
      return
    }
    notice = nil
    if !repos.contains(where: { $0.path == top }) {
      add(top)
      save()
    }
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

  // From a pull request to the same repository's graph.
  func show(repoAt path: String) {
    selectedPath = path
    section = .graph
    place = .git
  }

  func remove(_ repo: RepoModel) {
    repo.stop()
    repos.removeAll { $0.path == repo.path }
    if selectedPath == repo.path { selectedPath = repos.first?.path }
    save()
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
      for folder in found { await open(folder) }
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
    Task { await open(url) }
  }
}
