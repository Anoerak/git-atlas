import AppIntents
import GitAtlasKit
import SwiftUI
import WidgetKit

struct GitAtlasEntry: TimelineEntry {
  var date: Date
  var snapshot: WidgetSnapshot
  var repo: WidgetRepo?

  // The chosen repository, else (for the rebase widget) the first one with an operation stopped, else the first one.
  init(date: Date = .now, snapshot: WidgetSnapshot = SharedStore.readSnapshot() ?? .empty, repoID: String? = nil, preferOperation: Bool = false) {
    self.date = date
    self.snapshot = snapshot
    repo = snapshot.repos.first { $0.path == repoID } ?? (preferOperation ? snapshot.repos.first { $0.operation != nil } : nil) ?? snapshot.repos.first
  }
}

// Ages move on their own, so a timeline is refreshed every 20 minutes; the app asks for an earlier reload when something changes.
func timeline(_ entry: GitAtlasEntry) -> Timeline<GitAtlasEntry> {
  Timeline(entries: [entry], policy: .after(entry.date.addingTimeInterval(20 * 60)))
}

struct SnapshotProvider: TimelineProvider {
  func placeholder(in context: Context) -> GitAtlasEntry { GitAtlasEntry(snapshot: .empty) }
  func getSnapshot(in context: Context, completion: @escaping (GitAtlasEntry) -> Void) { completion(GitAtlasEntry()) }
  func getTimeline(in context: Context, completion: @escaping (Timeline<GitAtlasEntry>) -> Void) { completion(timeline(GitAtlasEntry())) }
}

struct RepoEntity: AppEntity {
  static let typeDisplayRepresentation: TypeDisplayRepresentation = "Repository"
  static let defaultQuery = RepoQuery()

  var id: String
  var name: String
  var displayRepresentation: DisplayRepresentation { DisplayRepresentation(title: "\(name)") }
}

struct RepoQuery: EntityQuery {
  private func all() -> [RepoEntity] { (SharedStore.readSnapshot()?.repos ?? []).map { RepoEntity(id: $0.path, name: $0.name) } }
  func entities(for identifiers: [String]) async throws -> [RepoEntity] { all().filter { identifiers.contains($0.id) } }
  func suggestedEntities() async throws -> [RepoEntity] { all() }
  func defaultResult() async -> RepoEntity? { all().first }
}

struct RepositoryIntent: WidgetConfigurationIntent {
  static let title: LocalizedStringResource = "Repository"
  static let description = IntentDescription("The repository this widget shows. Add the widget twice for two repositories.")

  @Parameter(title: "Repository") var repository: RepoEntity?
}

struct RepoProvider: AppIntentTimelineProvider {
  var preferOperation = false

  func placeholder(in context: Context) -> GitAtlasEntry { GitAtlasEntry(snapshot: .empty) }
  func snapshot(for configuration: RepositoryIntent, in context: Context) async -> GitAtlasEntry { entry(configuration) }
  func timeline(for configuration: RepositoryIntent, in context: Context) async -> Timeline<GitAtlasEntry> { GitAtlasWidgets.timeline(entry(configuration)) }

  private func entry(_ configuration: RepositoryIntent) -> GitAtlasEntry {
    GitAtlasEntry(repoID: configuration.repository?.id, preferOperation: preferOperation)
  }
}

func link(_ route: String, _ key: String? = nil, _ value: String? = nil) -> URL {
  var text = "gitatlas://\(route)"
  if let key, let value { text += "?\(key)=\(value.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")" }
  return URL(string: text) ?? URL(string: "gitatlas://pulls")!
}
