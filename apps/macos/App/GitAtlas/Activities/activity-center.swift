import AppKit
import GitAtlasKit
import Observation

// Everything that is going on, derived from the repositories, the process list and GitHub; nothing is stored that could go stale.
// A restart reads the same state again, so an operation that was stopped before the quit is still there.
@Observable
final class ActivityCenter {
  // Pushes found in the process list, and the short-lived ones (merged, review requested).
  var pushes: [Activity] = []
  var toasts: [Activity] = []
  // Counts the things that want the notch to open on them for a moment.
  var arrivalTick = 0
  var arrival: Activity?

  @ObservationIgnored weak var hub: AppHub?
  @ObservationIgnored let notifier = NotificationEngine()
  @ObservationIgnored let live = LiveActivityHost()
  @ObservationIgnored var pullTracker = PullTracker()
  @ObservationIgnored var operationTracker = OperationTracker()
  @ObservationIgnored var pushTracker = PushTracker()
  @ObservationIgnored var pushDirectories: [Int: String] = [:]
  @ObservationIgnored var fastUntil = Date.distantPast
  @ObservationIgnored var tasks: [Task<Void, Never>] = []
  // The notch says what it shows, so a notice for what is already open is skipped.
  @ObservationIgnored var notchState: () -> (open: Bool, surface: EventSurface?) = { (false, nil) }

  func attach(_ hub: AppHub) {
    self.hub = hub
    hub.github.onPulls = { [weak self] mine, review in self?.pullsLoaded(mine: mine, review: review) }
    notifier.opened = { [weak self] target in self?.hub?.front.open(target) }
    notifier.start()
    live.attach(self)
    tasks = [Task { await pollPushes() }, Task { await pollChecks() }]
  }

  // Most urgent first.
  var current: [Activity] {
    guard let hub else { return [] }
    var list: [Activity] = []
    for repo in hub.repos {
      if let status = repo.status, let item = operationActivity(repoName: repo.name, repoPath: repo.path, status: status) { list.append(item) }
    }
    list += pushes
    for pr in myPulls(hub) {
      if let item = checksActivity(pr, detail: hub.github.detail(repo: pr.repo, number: pr.number)) { list.append(item) }
    }
    list += toasts
    return list.filter { AppDefaults.shows($0.kind) }.sorted { ($0.urgency, $1.id) > ($1.urgency, $0.id) }
  }

  // What the two flanks of the notch show, honouring the setting.
  var compact: (left: Activity?, right: Activity?) {
    AppDefaults.activitiesIn == .menuBar ? (nil, nil) : compactPair(current)
  }

  func activity(id: String?) -> Activity? { id.flatMap { id in current.first { $0.id == id } } }

  private func myPulls(_ hub: AppHub) -> [PullRequest] {
    (hub.github.sections?[.mine]?.prs ?? []) + (hub.github.sections?[.drafts]?.prs ?? [])
  }

  // MARK: Events

  func statusRead(_ repo: RepoModel) {
    guard let status = repo.status else { return }
    guard let event = operationTracker.update(repoName: repo.name, repoPath: repo.path, status: status) else { return }
    if let item = operationActivity(repoName: repo.name, repoPath: repo.path, status: status) { arrive(item) }
    announce(event)
  }

  private func pullsLoaded(mine: [PullRequest], review: [PullRequest]) {
    let result = pullTracker.update(mine: mine, review: review)
    for event in result.events {
      if case let .reviewRequested(pr) = event { toast(reviewRequestedActivity(pr)) }
      announce(event)
    }
    for pr in result.gone { Task { await lookUpGone(pr) } }
  }

  // A pull request that left the open list was merged, or closed; the lookup says which.
  private func lookUpGone(_ pr: PullRequest) async {
    guard let hub else { return }
    await hub.github.loadDetail(repo: pr.repo, number: pr.number, force: true)
    guard let detail = hub.github.detail(repo: pr.repo, number: pr.number), detail.state == .merged else { return }
    toast(mergedActivity(detail))
    announce(.merged(detail))
  }

  // "Quiet for 1 hour" from the control: no banner and no card that opens by itself; the activities stay on the notch.
  private var quiet: Bool {
    #if DEBUG
    if ProcessInfo.processInfo.environment["GITATLAS_QUIET"] == "1" { return true }
    #endif
    return QuietState.read().isQuiet(at: Date())
  }

  private func announce(_ event: ActivityEvent) {
    guard AppDefaults.notificationsOn, !quiet else { return }
    let state = notchState()
    let windowFront = NSApp.isActive && NSApp.mainWindow != nil
    notifier.deliver(notificationPlan(for: event), looking: LookingAt(windowFront: windowFront, notchOpen: state.open, notchSurface: state.surface))
  }

  // A debug run that screenshots a card keeps it as long as it needs.
  static var holdOverride: Double? {
    #if DEBUG
    ProcessInfo.processInfo.environment["GITATLAS_ARRIVAL_HOLD"].flatMap(Double.init)
    #else
    nil
    #endif
  }

  func toast(_ item: Activity) {
    guard AppDefaults.shows(item.kind) else { return }
    toasts.removeAll { $0.id == item.id }
    toasts.append(item)
    arrive(item)
    let id = item.id
    Task { [weak self] in
      try? await Task.sleep(for: .seconds(Self.holdOverride ?? item.lasts ?? 6))
      self?.toasts.removeAll { $0.id == id }
    }
  }

  private func arrive(_ item: Activity) {
    guard !quiet, AppDefaults.shows(item.kind) else { return }
    arrival = item
    arrivalTick += 1
  }

  // MARK: Polling

  // Pushes are in the process list while they run; one that was and no longer is has finished, and checks usually follow.
  private func pollPushes() async {
    while !Task.isCancelled {
      let found = parsePushProcesses(await ProcessList.read())
      var items: [Activity] = []
      for process in found {
        if pushDirectories[process.pid] == nil {
          var found = process.directory
          if found == nil { found = await ProcessList.directory(of: process.pid) }
          if let found { pushDirectories[process.pid] = found }
        }
        let directory = pushDirectories[process.pid]
        let repo = directory.flatMap { directory in hub?.repos.first { directory == $0.path || directory.hasPrefix($0.path + "/") } }
        let name = repo?.name ?? directory.map { ($0 as NSString).lastPathComponent } ?? "git"
        items.append(pushActivity(process, repoName: name, repoPath: repo?.path, branch: repo?.status?.branch))
      }
      if pushTracker.update(found).isEmpty == false { fastUntil = Date().addingTimeInterval(120) }
      if items.map(\.id) != pushes.map(\.id) { pushes = items }
      try? await Task.sleep(for: .seconds(2))
    }
  }

  // The checks of my pull requests every 10 seconds while one runs, and for two minutes after a push.
  private func pollChecks() async {
    while !Task.isCancelled {
      try? await Task.sleep(for: .seconds(10))
      guard let hub, hub.github.isSignedIn else { continue }
      let pending = myPulls(hub).filter { $0.checks == .pending }
      guard !pending.isEmpty || Date() < fastUntil else { continue }
      await hub.github.refreshPulls()
      for pr in myPulls(hub).filter({ $0.checks == .pending }).prefix(3) {
        await hub.github.loadDetail(repo: pr.repo, number: pr.number, force: true)
      }
    }
  }
}
