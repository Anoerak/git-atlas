import Foundation
import GitAtlasKit
import Observation

// The signed-in GitHub account and everything fetched with it. Pull requests, the inbox and the detail cache are in extensions.
@Observable
final class GitHubModel {
  enum Session: Equatable {
    // The reason, when there is something to say.
    case signedOut(String?)
    case checking
    case signedIn
  }

  var session = Session.signedOut(nil)
  var host: String
  var info: TokenInfo?
  // The account's picture, once found. Nothing is shown for it until then, and initials stay if there is none.
  var avatarData: Data?

  // Pull requests
  var sections: SectionMap?
  var pullsLoading = false
  var pullsError: String?
  var pullsNote: String?
  var samlBlocked = false
  var device: DeviceSignIn?
  var pullsRefreshed: Date?
  var prView = PrView()
  var pullsFilter = ""
  var selectedPull: String?
  // Counts the clicks on the status line that ask to see a selection, so a list scrolls to it even when it was already selected.
  var revealTick = 0
  var localRepos: [String: String] = [:]

  // Inbox
  var inbox: [GithubNotification] = []
  var inboxLoaded = false
  var inboxError: String?
  var inboxRefreshed: Date?
  var notificationView = NotificationView()
  // What is asked of GitHub, left out of the list and counted; and whether the page shows what is left out.
  var inboxScope = AppDefaults.inboxScope {
    didSet {
      guard inboxScope != oldValue else { return }
      AppDefaults.inboxScope = inboxScope
      guard inboxScope.mode != oldValue.mode else { return }
      inboxEtag = nil
      Task { await refreshInbox() }
    }
  }
  var showHiddenThreads = false
  var inboxFilter = ""
  var selectedThread: String?

  // Pull request details, fetched when one is selected.
  var details: [String: PullRequestDetail] = [:]
  var detailErrors: [String: String] = [:]
  // The conversation panel under the table: what GitHub says about the selected pull request, and the patches of its files once one is opened.
  var conversations: [String: PullConversation] = [:]
  var conversationErrors: [String: String] = [:]
  var pullPatches: [String: [PullFilePatch]] = [:]
  var patchErrors: [String: String] = [:]
  // The file whose diff the panel shows, or nil for the conversation.
  var openPullFile: String?
  var pullPanelOpen = true
  // What may be done to a pull request, what is typed and not yet sent, and the thread being answered.
  var pullActions: [String: PullActions] = [:]
  var commentDrafts: [String: String] = [:]
  var replyTargets: [String: String] = [:]
  var commentRequest: CommentRequest?
  var writeErrors: [String: String] = [:]
  var writing = false
  // The links of the conversation page carry it, so text on the page cannot pose as one.
  @ObservationIgnored let actionKey = UUID().uuidString

  @ObservationIgnored var repoPaths: () -> [String] = { [] }
  // Called with every fresh load of the pull requests, so the activity centre can compare it with the last.
  @ObservationIgnored var onPulls: (([PullRequest], [PullRequest]) -> Void)?
  @ObservationIgnored var inboxEtag: String?
  @ObservationIgnored var pollInterval: TimeInterval = 60
  @ObservationIgnored var detailFetchedAt: [String: Date] = [:]
  @ObservationIgnored var conversationFetchedAt: [String: Date] = [:]
  @ObservationIgnored var loop: Task<Void, Never>?
  @ObservationIgnored var deviceTask: Task<Void, Never>?
  @ObservationIgnored let store: TokenStore
  // Debug builds can point the app at a local stand-in server instead of GitHub.
  @ObservationIgnored let apiBase: URL?

  private static let hostKey = "githubHost"

  var isSignedIn: Bool { session == .signedIn }

  init() {
    var base: URL?
    var service = "Git Atlas"
    #if DEBUG
    if let text = ProcessInfo.processInfo.environment["GITATLAS_GITHUB_BASE"], let url = URL(string: text) {
      base = url
      service = "Git Atlas (local stand-in)"
    }
    #endif
    apiBase = base
    store = KeychainTokenStore(service: service)
    host = AppDefaults.store.string(forKey: Self.hostKey) ?? GitHubEndpoints.dotCom
    if store.read(host: host) != nil {
      session = .checking
      Task { await restore() }
    }
  }

  func client(host: String? = nil) -> GitHubClient {
    let host = host ?? self.host
    let store = store
    return GitHubClient(endpoints: GitHubEndpoints(host: host, base: apiBase), token: { store.read(host: host) })
  }

  // The token stays in the Keychain; a restart asks GitHub whose it is and carries on.
  private func restore() async {
    do {
      info = try await checkToken(client())
      session = .signedIn
      startLoop()
      Task { await loadAvatar() }
    } catch GitHubError.rejected {
      signOut(message: String(localized: "GitHub rejected the saved token. Create a new one and sign in again."))
    } catch {
      session = .signedOut(String(localized: "Could not reach GitHub: \(describe(error)). The saved token is kept."))
    }
  }

  func signIn(hostText: String, token: String) async {
    let host = GitHubEndpoints.normalizeHost(hostText).isEmpty ? GitHubEndpoints.dotCom : GitHubEndpoints.normalizeHost(hostText)
    let token = token.trimmingCharacters(in: .whitespacesAndNewlines)
    guard !token.isEmpty else {
      session = .signedOut(String(localized: "Paste a token first."))
      return
    }
    session = .checking
    do {
      let found = try await checkToken(GitHubClient(endpoints: GitHubEndpoints(host: host, base: apiBase), token: { token }))
      try store.save(token, host: host)
      AppDefaults.store.set(host, forKey: Self.hostKey)
      self.host = host
      info = found
      session = .signedIn
      startLoop()
      Task { await loadAvatar() }
    } catch let error as KeychainError {
      session = .signedOut(String(localized: "The Keychain refused the token (status \(error.status))."))
    } catch {
      session = .signedOut(describe(error))
    }
  }

  func signOut(message: String? = nil) {
    loop?.cancel()
    loop = nil
    try? store.delete(host: host)
    info = nil
    avatarData = nil
    sections = nil
    inbox = []
    inboxLoaded = false
    inboxEtag = nil
    details = [:]
    detailFetchedAt = [:]
    pullActions = [:]
    commentDrafts = [:]
    replyTargets = [:]
    commentRequest = nil
    writeErrors = [:]
    selectedPull = nil
    selectedThread = nil
    pullsRefreshed = nil
    inboxRefreshed = nil
    pullsError = nil
    inboxError = nil
    session = .signedOut(message)
  }

  func describe(_ error: Error) -> String { (error as? GitHubError)?.message ?? error.localizedDescription }

  // Pull requests and the inbox on the intervals of Settings (5 minutes and 1 minute by default); the inbox never faster than GitHub asks.
  private func startLoop() {
    loop?.cancel()
    loop = Task { [weak self] in
      var lastPulls = Date.distantPast
      var lastInbox = Date.distantPast
      while !Task.isCancelled {
        guard let self else { return }
        if Date().timeIntervalSince(lastPulls) >= AppDefaults.pullsInterval {
          await refreshPulls()
          lastPulls = Date()
        }
        // GitHub's own poll interval is the floor for the inbox.
        if Date().timeIntervalSince(lastInbox) >= max(AppDefaults.inboxInterval, pollInterval) {
          await refreshInbox()
          await refreshSelectedDetail()
          lastInbox = Date()
        }
        try? await Task.sleep(for: .seconds(15))
      }
    }
  }

  func refreshAll() async {
    await refreshPulls()
    await refreshInbox()
    await refreshSelectedDetail()
  }

  // A rejected token is useless, so it is dropped; other failures are shown and the old data stays.
  func handle(_ error: Error) -> String {
    if error is CancellationError { return "" }
    if case GitHubError.rejected = error { signOut(message: String(localized: "GitHub rejected the token. Create a new one and sign in again.")) }
    return describe(error)
  }
}
