import Foundation
import GitAtlasKit
import Observation
import WidgetKit

// Writes what the widgets and the controls read: one small JSON file in the app group. A widget reload is asked for only when what
// a widget shows changed, because the system gives each widget a daily budget of reloads.
@MainActor
final class SnapshotWriter {
  private weak var app: AppModel?
  private var settling: Task<Void, Never>?
  private var lastContent: WidgetSnapshot?
  private var lastWrite = Date.distantPast
  private var graphs: [String: (status: StatusData?, graph: GraphData)] = [:]
  private var reading: Set<String> = []
  private(set) var latest: WidgetSnapshot?

  func attach(_ app: AppModel) {
    self.app = app
    arm()
  }

  // Reads everything the snapshot is made of and is told when any of it changes. The notification comes before the change lands,
  // so the next read waits two seconds, which also folds a burst of changes into one write.
  private func arm() {
    guard let app else { return }
    let snapshot = withObservationTracking { build(app) } onChange: { [weak self] in
      Task { @MainActor in self?.changed() }
    }
    publish(snapshot)
  }

  private func changed() {
    settling?.cancel()
    settling = Task { [weak self] in
      try? await Task.sleep(for: .seconds(2))
      guard !Task.isCancelled else { return }
      self?.arm()
    }
  }

  private func build(_ app: AppModel) -> WidgetSnapshot {
    let github = app.github
    // A poll that changed nothing still moves these, which is how an old snapshot gets its time refreshed.
    _ = (github.pullsRefreshed, github.inboxRefreshed)
    let repos = app.repos.map { SnapshotRepoInput(name: $0.name, path: $0.path, graph: $0.graph ?? cachedGraph($0), status: $0.status) }
    return makeSnapshot(
      signedIn: github.isSignedIn, login: github.info?.login, sections: github.sections, inbox: github.countedInbox, repos: repos,
      details: github.details, now: AppClock.now)
  }

  // Only the selected repository loads its graph; the others get a short one read here for the graph widget.
  private func cachedGraph(_ repo: RepoModel) -> GraphData? {
    if let hit = graphs[repo.path], hit.status == repo.status { return hit.graph }
    if repo.status != nil, !reading.contains(repo.path) { read(repo) }
    return graphs[repo.path]?.graph
  }

  private func read(_ repo: RepoModel) {
    reading.insert(repo.path)
    let status = repo.status
    Task { [weak self] in
      let graph = try? await readGraph(repo.git, filter: GraphFilter(), limit: 12)
      guard let self else { return }
      reading.remove(repo.path)
      if let graph {
        graphs[repo.path] = (status, graph)
        changed()
      }
    }
  }

  private func publish(_ next: WidgetSnapshot) {
    var content = next
    content.generatedAt = .distantPast
    let contentChanged = content != lastContent
    guard contentChanged || Date().timeIntervalSince(lastWrite) > 300 else { return }
    guard let data = try? encodeSnapshot(next), (try? SharedStore.writeSnapshot(data)) != nil else { return }
    lastContent = content
    lastWrite = Date()
    latest = next
    if contentChanged { WidgetCenter.shared.reloadAllTimelines() }
  }
}
