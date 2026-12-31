import GitAtlasKit
import Observation

// One repository as the window shows it: what git says now, what is selected, and the commit box.
// The watcher keeps it current, so nothing here refreshes on a timer.
@Observable
final class RepoModel: Identifiable {
  // What one read of the history takes, and each "Show more commits" adds.
  static var pageSize: Int { AppDefaults.commitsPerPage }

  let path: String
  let name: String
  let git: GitRunner

  var graph: GraphData?
  var status: StatusData?
  var refs: RefsData?
  // The branch kept in focus in the graph: its own commits stay at full strength and the rest fades.
  var focus: BranchFocus?
  var focusBadge: RefBadge?
  // The commit picked with "Select for Compare"; the next Compare on another commit uses it as the base.
  var pendingCompare: String?
  var filter = AppDefaults.graphFilter
  // Runs of plain commits the person opened, by the hash of their first commit.
  var expandedRuns: Set<String> = []
  var limit = RepoModel.pageSize
  var search = ""
  var searchOpen = false
  var searchState = SearchState()
  var compareState = CompareState()
  var reflogDialog: ReflogDialog?
  var lostDialog: LostDialog?
  // Possible secrets in what is about to be committed, without the dismissed ones, and what the last look saw.
  var stagedSecrets: [SecretFinding] = []
  @ObservationIgnored var checkedIndex = ""
  @ObservationIgnored var checkingSecrets = false
  @ObservationIgnored var secretsAreStale = false
  var secretsDialog: SecretsDialog?
  var removalDialog: RemovalDialog?
  @ObservationIgnored var removalTask: Task<Void, Never>?
  @ObservationIgnored var historyScan: Task<Void, Never>?
  // The deeper search of Lost and Found, stopped when its dialog closes.
  @ObservationIgnored var lostSearch: Task<Void, Never>?
  var pins: [Pin] = []
  var healthDialog: HealthDialog?
  var rebaseDialog: RebaseDialog?
  var notesDialog: NotesDialog?
  var whereDialog: WhereDialog?
  var writing = false
  var moveDialog: MoveDialog?
  var pickDialog: PickDialog?
  var mergeDialog: MergeDialog?
  var openPullDialog: OpenPullDialog?
  var openingPull = false
  // The assistant writing the text of that form, stopped when it closes.
  @ObservationIgnored var pullTextTask: Task<Void, Never>?
  @ObservationIgnored var planSequence = 0
  var selectedHash: String?
  // A commit the graph is asked to scroll to; the side panel sets it.
  var revealHash: String?
  var selected: CommitView?
  var failure: String?
  // The diff panel under the graph or the changes: the file it shows, and what git says about it.
  var diffTarget: DiffTarget?
  var lastDiff: DiffTarget?
  var diff: FileDiff?
  var diffFailure: String?
  // The commit box.
  var message = ""
  var amend = false
  var running: String?
  var actionFailure: ActionFailure?

  var id: String { path }
  var isActive = false { didSet { if isActive && !oldValue { Task { await reload() } } } }

  // Called after every read of the status.
  @ObservationIgnored var onStatus: ((RepoModel) -> Void)?
  @ObservationIgnored var watcher: RepoWatcher?
  @ObservationIgnored var searchTask: Task<Void, Never>?
  @ObservationIgnored var rebaseCheckTask: Task<Void, Never>?
  @ObservationIgnored var notesSequence = 0
  @ObservationIgnored var whereSequence = 0
  @ObservationIgnored var searchSequence = 0
  @ObservationIgnored var compareSequence = 0
  @ObservationIgnored var reloading = false
  @ObservationIgnored var dirty = false

  init(path: String) {
    self.path = path
    name = path.split(separator: "/").last.map(String.init) ?? path
    git = GitRunner(cwd: path)
    loadPins()
  }

  var changeCount: Int {
    guard let status else { return 0 }
    return status.staged.count + status.changed.count + status.untracked.count + status.conflicted.count
  }

  func start() async {
    watcher = await RepoWatcher.watch(git) { [weak self] in
      Task { @MainActor in await self?.reload() }
    }
    await reload()
  }

  func stop() {
    watcher?.stop()
    watcher = nil
  }
}

struct ActionFailure: Equatable {
  var message: String
  // Everything git and a hook printed, when there is more than the one line.
  var output: String?
}
