#if DEBUG
import AppKit
import GitAtlasKit

// Debug builds only. GITATLAS_NOTCH=open keeps the notch open, GITATLAS_NOTCH_CARD=<activity id prefix> opens it on that card, and GITATLAS_NOTCH_TAB=Graph|Changes|Pull requests|Inbox picks its tab, GITATLAS_SECTION=changes opens the Changes view, GITATLAS_PLACE=pulls|mine|drafts|all-open|inbox|inbox-all opens that
// pull request or inbox item, GITATLAS_GITHUB_BASE=<url> sends the GitHub calls to a local stand-in server, GITATLAS_SELECT=<hash prefix> selects that commit, GITATLAS_DIFF=<kind>:<path> opens a file's diff,
// GITATLAS_WIDTH=<points> and GITATLAS_HEIGHT=<points> set the window size, to check a narrow toolbar or a list that scrolls. GITATLAS_MOCK_TOKEN=<made-up token> signs in to the stand-in server
// without the form, and only when the GitHub calls go to a loopback address. GITATLAS_APPEARANCE=light|dark|system sets the appearance.
enum LaunchOptions {
  static func apply(_ app: AppModel, notch: NotchController) async {
    let environment = ProcessInfo.processInfo.environment
    if let appearance = environment["GITATLAS_APPEARANCE"], Appearance(rawValue: appearance) != nil { AppDefaults.store.set(appearance, forKey: StoreKey.appearance) }
    if let path = environment["GITATLAS_COPILOT_PATH"] { AppDefaults.store.set(path, forKey: StoreKey.copilotPath) }
    if let id = environment["GITATLAS_CLIENT_ID"], app.github.apiBase != nil { AppDefaults.store.set(id, forKey: StoreKey.githubClientID) }
    if environment["GITATLAS_DEVICE_SIGN_IN"] != nil, app.github.apiBase != nil, !app.github.isSignedIn { app.github.startDeviceSignIn(hostText: app.github.host) }
    if let token = environment["GITATLAS_MOCK_TOKEN"], !token.isEmpty, let host = app.github.apiBase?.host, host == "127.0.0.1" || host == "localhost" {
      for _ in 0..<20 where app.github.session == .checking { try? await Task.sleep(for: .milliseconds(100)) }
      if !app.github.isSignedIn { await app.github.signIn(hostText: app.github.host, token: token) }
    }
    if let path = environment["GITATLAS_REPORT"] {
      // What the app group and the system say, written for a check from outside: the shell cannot read the group folder.
      try? await Task.sleep(for: .seconds(15))
      let read = SharedStore.readSnapshot()
      var lines: [String] = []
      if let read {
        lines.append("snapshot readback: ok, \(read.repos.count) repositories, \(read.pulls.count) pull requests, \(read.threads.count) threads, \(read.checks.count) checks")
      } else {
        lines.append("snapshot readback: none")
      }
      lines.append("placement: \(AppDefaults.activitiesIn.rawValue)")
      lines.append("activities: " + app.activity.current.map { "\($0.kind.rawValue):\($0.repoName)" }.joined(separator: ", "))
      lines.append("live activity: " + app.activity.live.report)
      try? lines.joined(separator: "\n").write(toFile: path, atomically: true, encoding: .utf8)
    }
    if let folder = environment["GITATLAS_RENDER_WIDGETS"] {
      // Wait for the first full snapshot: signed in, pull requests and the repositories read.
      for _ in 0..<60 {
        try? await Task.sleep(for: .milliseconds(500))
        if let latest = app.snapshots.latest, latest.signedIn == app.github.isSignedIn, !latest.pulls.isEmpty || !app.github.isSignedIn, !latest.repos.isEmpty, latest.repos.allSatisfy({ !$0.rows.isEmpty }), latest.checks.allSatisfy({ !$0.rows.isEmpty }) {
          try? await Task.sleep(for: .seconds(3))
          WidgetRenderer.render(app.snapshots.latest ?? latest, to: folder, now: AppClock.now)
          break
        }
      }
    }
    if environment["GITATLAS_SECTION"] == "pulls" { app.place = .pulls(.needsYou) }
    if environment["GITATLAS_SECTION"] == "changes" { app.section = .changes }
    if environment["GITATLAS_SECTION"] == "graph" { app.section = .graph }
    if environment["GITATLAS_SECTION"] == "compare" { app.section = .compare }
    if let tab = environment["GITATLAS_NOTCH_TAB"].flatMap(NotchTab.init(rawValue:)) { notch.model.tab = tab }
    if environment["GITATLAS_NOTCH"] == "open" {
      notch.holdOpen = true
      notch.open(pinned: true)
    }
    // GITATLAS_REVEAL=<revision>: what a click on a branch or tag in the side panel does, for that revision.
    if let revision = environment["GITATLAS_REVEAL"] {
      var repo: RepoModel?
      for _ in 0..<100 where repo?.graph == nil {
        repo = app.current
        try? await Task.sleep(for: .milliseconds(100))
      }
      if let repo, let hash = await repo.git.probe(["rev-parse", "--verify", "-q", "\(revision)^{commit}"])?.trimmingCharacters(in: .whitespacesAndNewlines) {
        app.section = .changes
        try? await Task.sleep(for: .seconds(2))
        app.show(hash: hash, in: repo)
      }
    }
    // GITATLAS_VIEW=collapse,headings,runs=<n>,firstParent,noRemotes,noTags,noStashes sets the graph's view options.
    if let view = environment["GITATLAS_VIEW"] {
      var filter = AppDefaults.graphFilter
      for option in view.split(separator: ",") {
        let pair = option.split(separator: "=", maxSplits: 1).map(String.init)
        switch pair[0] {
        case "collapse": AppDefaults.store.set(true, forKey: StoreKey.collapseRuns)
        case "headings": AppDefaults.store.set(true, forKey: StoreKey.dateHeadings)
        case "runs": AppDefaults.store.set(Int(pair.count > 1 ? pair[1] : "") ?? 2, forKey: StoreKey.runLength)
        case "firstParent": filter.firstParent = true
        case "noRemotes": filter.remotes = false
        case "noTags": filter.tags = false
        case "noStashes": filter.stashes = false
        default: break
        }
      }
      AppDefaults.graphFilter = filter
      if let repo = app.current { await repo.setFilter(filter) }
    }
    // GITATLAS_COMPARE=<base>..<target>[,mode=tips|merge-base|working-tree] opens Compare; GITATLAS_COMPARE_FILE=<path> opens that file's diff.
    // GITATLAS_DIALOG=reflog|health|lost|secrets|remove opens a dialog (lost with its first row open);GITATLAS_HEALTH=kind=remote,filter=gone,query=<x>,tick=all|<branch name>.
    // GITATLAS_PIN=<hash prefix,hash prefix> pins those commits (the note is GITATLAS_ANSWER); GITATLAS_HIDE=<branch,branch> hides those branches from the graph.
    if ["GITATLAS_COMPARE", "GITATLAS_DIALOG", "GITATLAS_PIN", "GITATLAS_HIDE"].contains(where: { environment[$0] != nil }) {
      var repo: RepoModel?
      for _ in 0..<100 where repo?.graph == nil {
        repo = app.current
        try? await Task.sleep(for: .milliseconds(100))
      }
      if let repo, let spec = environment["GITATLAS_COMPARE"] {
        let parts = spec.split(separator: ",").map(String.init)
        let refs = parts[0].components(separatedBy: "..")
        let mode = parts.dropFirst().compactMap { $0.hasPrefix("mode=") ? CompareMode(rawValue: String($0.dropFirst(5))) : nil }.first
        if refs.count == 2 { await repo.openCompare(base: refs[0], target: refs[1], mode: mode) }
        if let path = environment["GITATLAS_COMPARE_FILE"], let data = repo.compareState.data, let file = data.files.first(where: { $0.path == path }) {
          await repo.showDiff(.compare(base: data.base, target: data.target, mode: data.mode, file: file))
        }
      }
      if let repo, let pins = environment["GITATLAS_PIN"] {
        for prefix in pins.split(separator: ",") {
          guard let row = repo.graph?.rows.first(where: { $0.hash.hasPrefix(prefix) }) else { continue }
          await repo.setPinned(row.hash, subject: row.subject, pinned: true)
        }
      }
      if let repo, let hidden = environment["GITATLAS_HIDE"] {
        for name in hidden.split(separator: ",") { await repo.toggleVisibility(String(name)) }
      }
      if let repo, let dialog = environment["GITATLAS_DIALOG"] {
        if dialog == "reflog" { await repo.openReflog() }
        if dialog == "secrets" { repo.openSecretSearch() }
        if dialog == "remove" { repo.openRemoval(path: ProcessInfo.processInfo.environment["GITATLAS_REMOVE"]) }
        if dialog == "lost" {
          await repo.openLost()
          if let first = repo.lostDialog?.tips?.first { await repo.toggleLost(first.commit.hash) }
        }
        if dialog == "health" {
          await repo.openHealth()
          for option in (environment["GITATLAS_HEALTH"] ?? "").split(separator: ",") {
            let pair = option.split(separator: "=", maxSplits: 1).map(String.init)
            guard pair.count == 2 else { continue }
            switch pair[0] {
            case "kind": repo.healthDialog?.view.kind = pair[1] == "remote" ? .remote : .branch
            case "filter": repo.healthDialog?.view.filter = HealthFilter(rawValue: pair[1]) ?? .all
            case "query": repo.healthDialog?.view.query = pair[1]
            case "tick":
              guard let dialog = repo.healthDialog, let data = dialog.data else { break }
              let rows = visibleBranches(data.branches, dialog.view).filter(\.isDeletable)
              repo.healthDialog?.selected = Set(rows.filter { pair[1] == "all" || $0.name == pair[1] }.map(\.fullName))
            default: break
            }
          }
        }
      }
    }
    // GITATLAS_SEARCH=<text> opens the search with that text; GITATLAS_SEARCH_OPTS=mode=content,case,regex,author=<x>,path=<x>,range=<week|month|quarter|year>.
    if let text = environment["GITATLAS_SEARCH"] {
      var repo: RepoModel?
      for _ in 0..<100 where repo?.graph == nil {
        repo = app.current
        try? await Task.sleep(for: .milliseconds(100))
      }
      if let repo {
        app.section = .graph
        for option in (environment["GITATLAS_SEARCH_OPTS"] ?? "").split(separator: ",") {
          let pair = option.split(separator: "=", maxSplits: 1).map(String.init)
          switch pair[0] {
          case "mode": repo.searchState.mode = SearchMode(rawValue: pair.count > 1 ? pair[1] : "") ?? .message
          case "case": repo.searchState.matchCase = true
          case "regex": repo.searchState.regex = true
          case "author": repo.searchState.author = pair.count > 1 ? pair[1] : nil
          case "path": repo.searchState.path = pair.count > 1 ? pair[1] : nil
          case "range": repo.searchState.range = DateRange(rawValue: pair.count > 1 ? pair[1] : "") ?? .any
          default: break
          }
        }
        repo.searchOpen = true
        repo.search = text
        repo.searchNow()
        // GITATLAS_SEARCH_SELECT=<hash prefix> then selects that result, as a click would.
        if let prefix = environment["GITATLAS_SEARCH_SELECT"] {
          for _ in 0..<100 where repo.searchState.result == nil { try? await Task.sleep(for: .milliseconds(100)) }
          if let hit = repo.searchState.result?.hits.first(where: { $0.hash.hasPrefix(prefix) }) { await repo.select(hit.hash) }
        }
      }
    }
    // GITATLAS_OPEN_SETTINGS=<seconds>: the gear menu's Settings entry, pressed after that long (the notch opens first, as it is when clicked).
    if let delay = environment["GITATLAS_OPEN_SETTINGS"].flatMap(Double.init) {
      notch.holdOpen = true
      notch.open(pinned: true)
      try? await Task.sleep(for: .seconds(delay))
      notch.openSettings()
    }
    // GITATLAS_NOTCH_CARD=<activity id prefix> opens the notch on that activity's card, to check the card's header against the camera.
    if let prefix = environment["GITATLAS_NOTCH_CARD"] {
      notch.holdOpen = true
      notch.open(pinned: true)
      for _ in 0..<150 {
        if let activity = app.activity.current.first(where: { $0.id.hasPrefix(prefix) }) { notch.showCard(activity.id); break }
        try? await Task.sleep(for: .milliseconds(100))
      }
    }
    switch environment["GITATLAS_PLACE"] {
    case "pulls": app.place = .pulls(.needsYou)
    case "mine": app.place = .pulls(.mine)
    case "drafts": app.place = .pulls(.drafts)
    case "all-open": app.place = .pulls(.allOpen)
    case "inbox": app.place = .inbox(.unread)
    case "inbox-all": app.place = .inbox(.all)
    default: break
    }
    // GITATLAS_PULL=<number> selects that pull request once the lists are in, and GITATLAS_PULL_FILE=<path> opens one of its files in the panel.
    if let number = environment["GITATLAS_PULL"].flatMap(Int.init) {
      for _ in 0..<100 {
        if let pr = app.github.allPulls().first(where: { $0.number == number }) {
          app.pages.selectedPull = pr.url
          if let path = environment["GITATLAS_PULL_FILE"] {
            // After the selection has settled, which resets the open file.
            try? await Task.sleep(for: .milliseconds(600))
            await app.github.openPullFile(path, repo: pr.repo, number: pr.number, on: app.pages)
          }
          // GITATLAS_PAGE_DUMP=<file> writes the conversation page's HTML there, to look at all of it in a browser.
          if let file = environment["GITATLAS_PAGE_DUMP"] {
            await app.github.loadConversation(repo: pr.repo, number: pr.number)
            if let found = app.github.conversation(repo: pr.repo, number: pr.number) {
              let dark = environment["GITATLAS_APPEARANCE"] == "dark"
              let page = pullPageHTML(PullPageInput(conversation: found, checks: [], reviewDecision: .changesRequested, mergeable: .mergeable, dark: dark, ago: { $0 }))
              try? page.write(toFile: file, atomically: true, encoding: .utf8)
            }
          }
          break
        }
        try? await Task.sleep(for: .milliseconds(200))
      }
    }
    // GITATLAS_THREAD=1 selects the first pull request notification, to see its panel in the Inbox.
    if environment["GITATLAS_THREAD"] != nil {
      for _ in 0..<100 {
        if let item = app.github.inbox.first(where: { $0.subjectType == "PullRequest" && $0.number != nil }) {
          app.pages.selectedThread = item.id
          break
        }
        try? await Task.sleep(for: .milliseconds(200))
      }
    }
    if let height = environment["GITATLAS_HEIGHT"].flatMap(Double.init) {
      for _ in 0..<30 {
        if let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }), abs(window.frame.height - height) > 1 {
          var frame = window.frame
          frame.origin.y += frame.height - height
          frame.size.height = height
          window.setFrame(frame, display: true)
        }
        try? await Task.sleep(for: .milliseconds(500))
      }
    }
    if let width = environment["GITATLAS_WIDTH"].flatMap(Double.init) {
      // A tiling window manager resizes the window after launch, so the width is applied again for a few seconds.
      for _ in 0..<30 {
        if let window = NSApp.windows.first(where: { $0.isVisible && $0.canBecomeMain }), abs(window.frame.width - width) > 1 {
          var frame = window.frame
          frame.size.width = width
          window.setFrame(frame, display: true)
        }
        try? await Task.sleep(for: .milliseconds(500))
      }
    }
    let prefix = environment["GITATLAS_SELECT"]
    if let prefix {
      for _ in 0..<100 {
        if let repo = app.current, let row = repo.graph?.rows.first(where: { $0.hash.hasPrefix(prefix) }) {
          await repo.select(row.hash)
          break
        }
        try? await Task.sleep(for: .milliseconds(100))
      }
    }
    if let spec = environment["GITATLAS_DIFF"] { await openDiff(spec, app, selected: prefix) }
    if let spec = environment["GITATLAS_ACT"] { await LaunchActions.run(spec, app) }
  }

  // GITATLAS_DIFF=<staged|unstaged|untracked|conflicted|commit>:<path> opens that file's diff; a commit's file is the selected commit's.
  private static func openDiff(_ spec: String, _ app: AppModel, selected prefix: String?) async {
    let parts = spec.split(separator: ":", maxSplits: 1).map(String.init)
    guard parts.count == 2 else { return }
    let path = parts[1]
    for _ in 0..<100 {
      try? await Task.sleep(for: .milliseconds(100))
      guard let repo = app.current, let status = repo.status else { continue }
      func find(_ files: [FileChange]) -> FileChange? { files.first { $0.path == path } }
      switch parts[0] {
      case "staged": if let file = find(status.staged) { return await repo.showDiff(.staged(file)) }
      case "unstaged": if let file = find(status.changed) { return await repo.showDiff(.unstaged(file)) }
      case "untracked": if let file = find(status.untracked) { return await repo.showDiff(.untracked(file)) }
      case "conflicted": if let file = find(status.conflicted) { return await repo.showDiff(.conflicted(file)) }
      case "commit":
        if let view = repo.selected, prefix.map({ view.detail.hash.hasPrefix($0) }) ?? true, let file = view.files.first(where: { $0.path == path }) {
          return await repo.showDiff(.commit(hash: view.detail.hash, parent: view.detail.parents.first, file: file))
        }
      default: return
      }
    }
  }
}
#endif
