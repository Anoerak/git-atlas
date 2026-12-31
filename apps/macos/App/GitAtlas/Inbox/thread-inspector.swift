import AppKit
import GitAtlasKit
import SwiftUI

// A notification in the inspector. A pull request shows what the pull requests table shows; anything else shows the thread itself.
struct ThreadInspector: View {
  let github: GitHubModel
  let item: GithubNotification

  private var sentence: String {
    switch item.reason {
    case "review_requested": String(localized: "Review requested from you")
    case "assign": String(localized: "Assigned to you")
    case "mention": String(localized: "You were mentioned")
    case "team_mention": String(localized: "Your team was mentioned")
    case "author": String(localized: "You opened it")
    default: github.reasonLabel(item)
    }
  }

  var body: some View {
    if item.subjectType == "PullRequest", let number = item.number {
      PullDetailContent(github: github, repo: item.repo, number: number, fallback: nil, reason: sentence, title: item.title, open: { github.open(item) }, opensFiles: true) { buttons }
        .task(id: item.id) { await github.loadDetail(repo: item.repo, number: number) }
    } else {
      plain
    }
  }

  private var buttons: some View {
    Group {
      Button { Task { await github.markDone([item.id]) } } label: { Label("Done", systemImage: "checkmark") }.buttonStyle(.glass)
      Button { Task { await github.markDone([item.id], mute: true) } } label: { Label("Mute", systemImage: "bell.slash") }.buttonStyle(.glass)
    }
  }

  private var plain: some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 10) {
        HStack(alignment: .firstTextBaseline, spacing: 6) {
          Image(systemName: icon(item.subjectType)).foregroundStyle(Theme.muted).frame(width: 18)
          Text(item.title).font(.system(size: 14, weight: .semibold)).foregroundStyle(Theme.strong).lineSpacing(2)
        }
        Text(item.repo + (item.number.map { " #\($0)" } ?? "")).foregroundStyle(Theme.dim)
        line(String(localized: "Reason"), sentence)
        line(String(localized: "Type"), typeText(item.subjectType))
        line(String(localized: "Updated"), parseTimestamp(item.updatedAt).map { Format.absolute(Int($0.timeIntervalSince1970)) } ?? "")
      }
      .padding(14).frame(maxWidth: .infinity, alignment: .leading)
    }
    .safeAreaInset(edge: .bottom, spacing: 0) {
      GlassEffectContainer(spacing: 8) {
        HStack(spacing: 8) {
          Button { github.open(item) } label: { Label("Open", systemImage: "arrow.up.right.square") }.buttonStyle(.glassProminent).tint(Theme.accent)
          buttons
        }
        .frame(maxWidth: .infinity, alignment: .leading).padding(12)
      }
    }
  }

  private func line(_ label: String, _ text: String) -> some View {
    HStack(alignment: .firstTextBaseline, spacing: 8) {
      Text(label).foregroundStyle(Theme.muted).frame(width: 64, alignment: .leading)
      Text(text)
    }
  }
}
