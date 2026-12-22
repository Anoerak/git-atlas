import GitAtlasKit
import SwiftUI
import WidgetKit

struct BranchWidget: Widget {
  var body: some WidgetConfiguration {
    AppIntentConfiguration(kind: "dev.gitatlas.branch", intent: RepositoryIntent.self, provider: RepoProvider()) { entry in
      BranchWidgetView(entry: entry).widgetURL(link("changes", "path", entry.repo?.path))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Branch")
    .description("The branch of a repository: ahead, changes, its pull request and checks.")
    .supportedFamilies([.systemSmall, .systemMedium])
  }
}

struct BranchWidgetView: View {
  @Environment(\.widgetFamily) private var family
  var entry: GitAtlasEntry

  var body: some View {
    if family == .systemSmall { BranchSmallView(repo: entry.repo) } else { BranchMediumView(repo: entry.repo, now: entry.date) }
  }
}

struct NeedsWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "dev.gitatlas.needs", provider: SnapshotProvider()) { entry in
      NeedsSmallView(snapshot: entry.snapshot, now: entry.date).widgetURL(link("pulls"))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Needs you")
    .description("Reviews asked of you and your pull requests that need attention.")
    .supportedFamilies([.systemSmall])
  }
}

struct PullsWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "dev.gitatlas.pulls", provider: SnapshotProvider()) { entry in
      PullsMediumView(snapshot: entry.snapshot, now: entry.date).widgetURL(link("pulls"))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Pull requests")
    .description("What needs you first, with checks and age.")
    .supportedFamilies([.systemMedium])
  }
}

struct ChecksWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "dev.gitatlas.checks", provider: SnapshotProvider()) { entry in
      ChecksWidgetView(entry: entry).widgetURL(entry.snapshot.checks.first.map { link("pull", "url", $0.url) } ?? link("pulls"))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Checks")
    .description("The checks running on your pull request, as a ring and per check.")
    .supportedFamilies([.systemSmall, .systemMedium])
  }
}

struct ChecksWidgetView: View {
  @Environment(\.widgetFamily) private var family
  var entry: GitAtlasEntry

  var body: some View {
    if family == .systemSmall { ChecksSmallView(checks: entry.snapshot.checks.first, now: entry.date) } else { ChecksMediumView(checks: entry.snapshot.checks.first, now: entry.date) }
  }
}

struct RebaseWidget: Widget {
  var body: some WidgetConfiguration {
    AppIntentConfiguration(kind: "dev.gitatlas.rebase", intent: RepositoryIntent.self, provider: RepoProvider(preferOperation: true)) { entry in
      RebaseSmallView(repo: entry.repo).widgetURL(link("changes", "path", entry.repo?.path))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Rebase stopped")
    .description("A rebase, merge, cherry-pick or revert that stopped, with its files in conflict.")
    .supportedFamilies([.systemSmall])
  }
}

struct InboxWidget: Widget {
  var body: some WidgetConfiguration {
    StaticConfiguration(kind: "dev.gitatlas.inbox", provider: SnapshotProvider()) { entry in
      InboxMediumView(snapshot: entry.snapshot, now: entry.date).widgetURL(link("inbox"))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Inbox")
    .description("Unread GitHub notifications.")
    .supportedFamilies([.systemMedium])
  }
}

struct GraphWidget: Widget {
  var body: some WidgetConfiguration {
    AppIntentConfiguration(kind: "dev.gitatlas.graph", intent: RepositoryIntent.self, provider: RepoProvider()) { entry in
      GraphLargeView(repo: entry.repo, snapshot: entry.snapshot, now: entry.date).widgetURL(link("graph", "path", entry.repo?.path))
        .containerBackground(.fill.tertiary, for: .widget)
    }
    .configurationDisplayName("Graph and pull requests")
    .description("The graph of a repository with what needs you below it.")
    .supportedFamilies([.systemLarge])
  }
}
