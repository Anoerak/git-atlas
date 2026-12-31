import AppKit
import GitAtlasKit
import Observation

// What Settings holds for "Check for updates".
enum UpdateChoice: String, CaseIterable, Identifiable {
  case never, tell, download

  var id: String { rawValue }

  var label: String {
    switch self {
    case .never: String(localized: "Never")
    case .tell: String(localized: "Tell me")
    case .download: String(localized: "Download them")
    }
  }
}

// Looks for a newer release and fetches it, once for all windows. It never installs: the file is left in Downloads.
@Observable final class Updates {
  enum State: Equatable {
    case idle, checking, current
    case found(AppUpdate)
    case fetching(AppUpdate)
    case fetched(AppUpdate, URL)
    case checkFailed(String)
    case fetchFailed(AppUpdate, String)

    var update: AppUpdate? {
      switch self {
      case .found(let update), .fetching(let update), .fetched(let update, _), .fetchFailed(let update, _): update
      case .idle, .checking, .current, .checkFailed: nil
      }
    }
  }

  private(set) var state = State.idle
  // A check that was asked for also says that there is nothing; one that runs by itself does not.
  private var asked = false
  private var dismissed = false
  @ObservationIgnored private var started = false

  // What the last check found is kept, so that a restart neither forgets it nor claims that nothing was looked for.
  init() {
    if let data = AppDefaults.store.data(forKey: StoreKey.updateFound),
       let found = try? JSONDecoder().decode(AppUpdate.self, from: data), isNewerVersion(found.version, than: Self.running) {
      state = .found(found)
      // With checks off, a find of an earlier manual one stays in Settings and the window stays quiet.
      dismissed = Self.choice == .never
    } else if !updateIsDue(now: Date(), last: Self.lastChecked) {
      state = .current
    }
  }

  private static var running: String { Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "" }
  private static var lastChecked: Date? { AppDefaults.store.object(forKey: StoreKey.updateChecked) as? Date }

  static var choice: UpdateChoice { AppDefaults.store.string(forKey: StoreKey.updateChecks).flatMap(UpdateChoice.init) ?? .never }

  // The words for where things stand, in the strip above a window and in Settings.
  var status: String {
    switch state {
    case .idle: String(localized: "Not checked yet.")
    case .checking: String(localized: "Checking for updates…")
    case .current: String(localized: "Git Atlas is up to date.")
    case .found(let update): String(localized: "Git Atlas \(update.version) is available.")
    case .fetching(let update): String(localized: "Downloading \(update.file)…")
    case .fetched(_, let file): String(localized: "Downloaded and checked: \(file.lastPathComponent). Unzip it and move Git Atlas to Applications.")
    case .checkFailed(let why): String(localized: "Could not check for updates: \(why)")
    case .fetchFailed(_, let why): String(localized: "The download failed: \(why)")
    }
  }

  var showsBanner: Bool {
    if dismissed { return false }
    return switch state {
    case .found, .fetching, .fetched, .fetchFailed: true
    case .checking, .current, .checkFailed: asked
    case .idle: false
    }
  }

  var busy: Bool {
    switch state {
    case .checking, .fetching: true
    default: false
    }
  }

  // Looks a while after the start and then by the hour, when that is chosen and the last look is a day old.
  func start() {
    guard !started else { return }
    started = true
    Task {
      // Found before this start and not fetched yet: a file that is already there is not fetched again.
      if Self.choice == .download { await download() }
      try? await Task.sleep(for: .seconds(firstLook))
      while !Task.isCancelled {
        if Self.choice != .never, updateIsDue(now: Date(), last: Self.lastChecked) {
          await check(asked: false)
        }
        try? await Task.sleep(for: .seconds(3600))
      }
    }
  }

  func choiceChanged() async {
    guard Self.choice != .never else { return }
    dismissed = false
    await check(asked: false)
  }

  func check(asked: Bool) async {
    if asked { dismissed = false }
    // One that is asked for while another runs takes that one's answer.
    if busy {
      self.asked = self.asked || asked
      return
    }
    self.asked = asked
    let before = state
    state = .checking
    do {
      let update = try await checkForUpdate(running: Self.running, source: source)
      AppDefaults.store.set(Date(), forKey: StoreKey.updateChecked)
      AppDefaults.store.set(update.flatMap { try? JSONEncoder().encode($0) }, forKey: StoreKey.updateFound)
      guard let update else {
        state = .current
        hideSoon()
        return
      }
      // What was already fetched stays as it is.
      if case .fetched(let had, _) = before, had == update {
        state = before
        return
      }
      if before.update != update { dismissed = false }
      state = .found(update)
      if Self.choice == .download { await download() }
    } catch {
      // A check that ran by itself does not take away what an earlier one found.
      state = !self.asked && before.update != nil ? before : .checkFailed(words(error))
    }
  }

  func download() async {
    let update: AppUpdate
    switch state {
    case .found(let found), .fetchFailed(let found, _): update = found
    default: return
    }
    dismissed = false
    state = .fetching(update)
    do {
      state = .fetched(update, try await downloadUpdate(update, into: folder()))
    } catch {
      state = .fetchFailed(update, words(error))
    }
  }

  func showFile() {
    if case .fetched(_, let file) = state { NSWorkspace.shared.activateFileViewerSelecting([file]) }
  }

  func showPage() {
    if let page = state.update?.page { NSWorkspace.shared.open(page) }
  }

  func dismiss() {
    dismissed = true
    asked = false
  }

  private func hideSoon() {
    Task {
      try? await Task.sleep(for: .seconds(6))
      if state == .current { asked = false }
    }
  }

  private func words(_ error: Error) -> String { (error as? GitHubError)?.message ?? error.localizedDescription }

  private var firstLook: Int {
    #if DEBUG
    if ProcessInfo.processInfo.environment["GITATLAS_UPDATE_BASE"] != nil { return 3 }
    #endif
    return 60
  }

  private var source: UpdateSource {
    #if DEBUG
    // A debug build can ask the local stand-in instead of GitHub.
    if let text = ProcessInfo.processInfo.environment["GITATLAS_UPDATE_BASE"], let base = URL(string: text),
       base.host == "127.0.0.1" || base.host == "localhost" {
      return UpdateSource(api: base, site: base)
    }
    #endif
    return UpdateSource()
  }

  private func folder() throws -> URL {
    #if DEBUG
    if let path = ProcessInfo.processInfo.environment["GITATLAS_UPDATE_FOLDER"] { return URL(fileURLWithPath: path) }
    #endif
    return try FileManager.default.url(for: .downloadsDirectory, in: .userDomainMask, appropriateFor: nil, create: false)
  }
}
