import Foundation
import GitAtlasKit

// Where the app keeps its settings. A debug run against the local stand-in server has a store of its own, so it never touches the real one.
enum AppDefaults {
  static let store: UserDefaults = {
    #if DEBUG
    if ProcessInfo.processInfo.environment["GITATLAS_GITHUB_BASE"] != nil, let standIn = UserDefaults(suiteName: "dev.gitatlas.GitAtlas.standin") { return standIn }
    #endif
    return .standard
  }()
}

// The keys of what the tables remember.
enum StoreKey {
  static let collapsedPullGroups = "collapsedPullGroups"
  static let collapsedInboxGroups = "collapsedInboxGroups"
  static let appearance = "appearance"
  static let look = "look"
  static let appIcon = "appIcon"
  static let updateChecks = "updateChecks"
  static let updateChecked = "updateChecked"
  static let updateFound = "updateFound"
  static let dismissedSecrets = "dismissedSecrets"
  static let collapsedDirs = "collapsedDirs"
  static let fileView = "fileView"
  static let diffPanelHeight = "diffPanelHeight"
  static let diffMode = "diffMode"
  static let pullPanelHeight = "pullPanelHeight"
  static let diffAddedLight = "diffAddedLight"
  static let diffRemovedLight = "diffRemovedLight"
  static let diffAddedDark = "diffAddedDark"
  static let diffRemovedDark = "diffRemovedDark"
  static let gravatar = "gravatar"
  static let githubClientID = "githubClientID"
  static let githubProjects = "githubProjects"
  static let flatBranches = "flatBranches"
  static let copilotEnabled = "copilotEnabled"
  static let copilotConfirm = "copilotConfirm"
  static let copilotModel = "copilotModel"
  static let copilotPath = "copilotPath"
  static let assistProvider = "assistProvider"
  static let assistCommand = "assistCommand"
  // A model and a path are kept for each tool. Copilot keeps the names it had when it was the only one.
  static func assistModel(_ provider: AssistProvider) -> String { provider == .copilot ? copilotModel : "assistModel.\(provider.rawValue)" }
  static func assistPath(_ provider: AssistProvider) -> String { provider == .copilot ? copilotPath : "assistPath.\(provider.rawValue)" }
  static let commitsPerPage = "commitsPerPage"
  static let hoverCards = "hoverCards"
  static let hoverDelay = "hoverDelay"
  static let allowForcePush = "allowForcePush"
  static let collapseRuns = "collapseRuns"
  static let runLength = "runLength"
  static let dateHeadings = "dateHeadings"
  static let graphFilter = "graphFilter"
  static let pins = "pins"
  static let notchTab = "notchTab"
  static let notchMode = "notchMode"
  static let notchOpenOn = "notchOpenOn"
  static let notchHoverDelay = "notchHoverDelay"
  static let notchExpanded = "notchExpanded"
  static let showMenuBarItem = "showMenuBarItem"
  static let guideSeen = "guideSeen"
  static let notchInboxAll = "notchInboxAll"
  static let hideMenuBarItemUntilNeeded = "hideMenuBarItemUntilNeeded"
  static let activitiesIn = "activitiesIn"
  static let notchLine = "notchLine"
  static let notificationsOn = "notificationsOn"
  static let pullsInterval = "pullsInterval"
  static let inboxInterval = "inboxInterval"
  // One switch for each kind of activity: "activity.<kind>".
  static func activity(_ kind: ActivityKind) -> String { "activity.\(kind.rawValue)" }
}

// Where the activities show: the notch, the menu bar (the system's Live Activity), or both.
enum ActivityPlacement: String, CaseIterable, Identifiable {
  case notch = "Notch"
  case menuBar = "Menu bar"
  case both = "Both"

  var title: String {
    switch self {
    case .notch: String(localized: "Notch")
    case .menuBar: String(localized: "Menu bar")
    case .both: String(localized: "Both")
    }
  }
  var id: String { rawValue }
}

// What the notch does on a display that has none, and when it opens.
enum NotchDisplayMode: String, CaseIterable, Identifiable {
  case draw = "Draw one"
  case menuBarOnly = "Menu bar item only"

  var title: String {
    switch self {
    case .draw: String(localized: "Draw one")
    case .menuBarOnly: String(localized: "Menu bar item only")
    }
  }
  var id: String { rawValue }
}

enum NotchOpenMode: String, CaseIterable, Identifiable {
  case hover = "On hover"
  case click = "On click"

  var title: String {
    switch self {
    case .hover: String(localized: "On hover")
    case .click: String(localized: "On click")
    }
  }
  var id: String { rawValue }
}

extension AppDefaults {
  // Author pictures: a hash of each commit author's email goes to Gravatar, or the account number of a noreply address to GitHub.
  static var gravatar: Bool { (store.object(forKey: StoreKey.gravatar) as? Bool) ?? true }

  // A debug build can send the lookups to the local stand-in instead of Gravatar and GitHub.
  static var gravatarBase: String {
    #if DEBUG
    if let base = ProcessInfo.processInfo.environment["GITATLAS_AVATAR_BASE"], let host = URL(string: base)?.host, host == "127.0.0.1" || host == "localhost" { return base }
    #endif
    return "https://gravatar.com/avatar/"
  }

  static var githubPictureBase: String {
    gravatarBase == "https://gravatar.com/avatar/" ? "https://avatars.githubusercontent.com/u/" : gravatarBase + "github-"
  }

  static var notchMode: NotchDisplayMode { NotchDisplayMode(rawValue: store.string(forKey: StoreKey.notchMode) ?? "") ?? .draw }
  static var notchOpenOn: NotchOpenMode { NotchOpenMode(rawValue: store.string(forKey: StoreKey.notchOpenOn) ?? "") ?? .hover }
  static var activitiesIn: ActivityPlacement { ActivityPlacement(rawValue: store.string(forKey: StoreKey.activitiesIn) ?? "") ?? .notch }
  // Off by default, as git.allowForcePush is in VS Code: a rewritten branch is then not pushed over the remote copy.
  // The first-parent, remotes, tags and stashes switches stay as they were left; the branches ticked do not.
  static var graphFilter: GraphFilter {
    get {
      guard let data = store.data(forKey: StoreKey.graphFilter), var saved = try? JSONDecoder().decode(GraphFilter.self, from: data) else { return GraphFilter() }
      saved.branches = .all
      return saved
    }
    set { store.set(try? JSONEncoder().encode(newValue), forKey: StoreKey.graphFilter) }
  }
  static var copilotEnabled: Bool { (store.object(forKey: StoreKey.copilotEnabled) as? Bool) ?? true }
  static var copilotConfirm: Bool { (store.object(forKey: StoreKey.copilotConfirm) as? Bool) ?? true }
  // Who writes commit messages and pull request text. The switches to show the buttons and to ask first are named after Copilot.
  static var assist: AssistConfig {
    let provider = AssistProvider(saved: store.string(forKey: StoreKey.assistProvider) ?? "")
    return AssistConfig(
      provider: provider, toolPath: store.string(forKey: StoreKey.assistPath(provider)) ?? "",
      model: store.string(forKey: StoreKey.assistModel(provider)) ?? "", command: store.string(forKey: StoreKey.assistCommand) ?? "")
  }
  static var allowForcePush: Bool { (store.object(forKey: StoreKey.allowForcePush) as? Bool) ?? false }
  static var notificationsOn: Bool { (store.object(forKey: StoreKey.notificationsOn) as? Bool) ?? true }
  static var commitsPerPage: Int { min(max((store.object(forKey: StoreKey.commitsPerPage) as? Int) ?? 500, 50), 5000) }
  // Seconds between two reads of the pull requests, and the least between two reads of the inbox (GitHub may ask for longer).
  static var pullsInterval: TimeInterval { TimeInterval((store.object(forKey: StoreKey.pullsInterval) as? Int) ?? 300) }
  static var inboxInterval: TimeInterval { TimeInterval((store.object(forKey: StoreKey.inboxInterval) as? Int) ?? 60) }
  static func shows(_ kind: ActivityKind) -> Bool { (store.object(forKey: StoreKey.activity(kind)) as? Bool) ?? true }
  static var notchLine: Bool { (store.object(forKey: StoreKey.notchLine) as? Bool) ?? true }
  static var hoverDelay: Int { (store.object(forKey: StoreKey.notchHoverDelay) as? Int) ?? 300 }
}

extension AppDefaults {
  // Pinned commits, kept per repository on this machine and never written to git.
  static func pins(for repo: String) -> [Pin] {
    guard let data = store.data(forKey: StoreKey.pins), let all = try? JSONDecoder().decode([String: [Pin]].self, from: data) else { return [] }
    return all[repo] ?? []
  }

  static func setPins(_ pins: [Pin], for repo: String) {
    var all = (store.data(forKey: StoreKey.pins)).flatMap { try? JSONDecoder().decode([String: [Pin]].self, from: $0) } ?? [:]
    all[repo] = pins.isEmpty ? nil : pins
    store.set(try? JSONEncoder().encode(all), forKey: StoreKey.pins)
  }
}

extension AppDefaults {
  // Groups are remembered by title, one per line.
  static func collapsed(_ key: String) -> Set<String> { Set((store.string(forKey: key) ?? "").split(separator: "\n").map(String.init)) }
  static func setCollapsed(_ titles: Set<String>, for key: String) { store.set(titles.sorted().joined(separator: "\n"), forKey: key) }
}

// What the inbox gathers, shows and counts.
extension AppDefaults {
  static var inboxScope: InboxScope {
    get {
      InboxScope(
        mode: InboxMode(rawValue: store.string(forKey: "inboxMode") ?? "") ?? .all,
        hiddenReasons: Set(store.stringArray(forKey: "inboxHiddenReasons") ?? []),
        hiddenPlaces: (store.stringArray(forKey: "inboxHiddenPlaces") ?? []).compactMap(inboxPlace),
        countOwn: store.bool(forKey: "inboxCountOwn"))
    }
    set {
      store.set(newValue.mode.rawValue, forKey: "inboxMode")
      store.set(newValue.hiddenReasons.sorted(), forKey: "inboxHiddenReasons")
      store.set(newValue.hiddenPlaces, forKey: "inboxHiddenPlaces")
      store.set(newValue.countOwn, forKey: "inboxCountOwn")
    }
  }
}
