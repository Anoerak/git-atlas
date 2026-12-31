import GitAtlasKit
import SwiftUI

struct ChecksCardBody: View {
  let checks: ChecksBody
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      HStack(spacing: 6) {
        Text(checks.title).fontWeight(.semibold).lineLimit(1)
        Text(shortName(checks.repo)).foregroundStyle(Theme.secondary)
      }
      if checks.checks.isEmpty {
        Text(summary).foregroundStyle(Theme.secondary)
      } else {
        VStack(spacing: 0) {
          ForEach(Array(checks.checks.prefix(7))) { check in
            HStack(spacing: 8) {
              Image(systemName: symbol(check.status)).foregroundStyle(color(check.status)).frame(width: 18)
              Text(check.name)
              Spacer()
              Text(check.duration(now: AppClock.now) ?? String(localized: "queued")).foregroundStyle(Theme.faint).monospacedDigit()
            }
            .frame(height: 26)
          }
        }
      }
      HStack(spacing: 8) {
        Button { app.open(.pull(url: checks.url)); controller.close() } label: { Label("Open #\(String(checks.number))", systemImage: "arrow.triangle.pull") }
          .buttonStyle(.glassProminent)
        Button { app.open(.web(url: checks.url)) } label: { Label("Open on GitHub", systemImage: "arrow.up.forward.app") }
          .buttonStyle(.glass)
      }
    }
  }

  private var summary: String {
    guard let c = checks.counts else { return String(localized: "Checks are running.") }
    return String(localized: "\(c.passed) passed, \(c.failed) failed, \(c.pending) still running.")
  }

  private func symbol(_ status: CheckStatus) -> String {
    switch status {
    case .passed: "checkmark.circle"
    case .failed: "xmark.circle"
    case .running: "circle.dotted"
    case .queued: "circle.dashed"
    }
  }

  private func color(_ status: CheckStatus) -> Color {
    switch status {
    case .passed: Theme.passing
    case .failed: Theme.failing
    case .running: Theme.running
    case .queued: Theme.faint
    }
  }
}

private func shortName(_ repo: String) -> String { repo.split(separator: "/").last.map(String.init) ?? repo }

struct PushCardBody: View {
  let activity: Activity
  let push: PushBody
  let repo: RepoModel?
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(alignment: .leading, spacing: 10) {
      HStack(spacing: 6) {
        if let branch = push.branch { Text(branch).fontWeight(.bold) }
        if let remote = push.remote {
          Text("to").foregroundStyle(Theme.secondary)
          Text(remote).fontWeight(.bold)
        }
        Text("· started outside Git Atlas").foregroundStyle(Theme.secondary)
      }
      ProgressView().progressViewStyle(.linear).tint(Theme.accent)
      Text("Git Atlas cannot see how far it has come, so the bar only moves. It ends when the push does.").foregroundStyle(Theme.faint)
      if let path = activity.repoPath {
        Button { app.open(.graph(repoPath: path)); controller.close() } label: { Label("Show in graph", systemImage: "point.3.connected.trianglepath.dotted") }
          .buttonStyle(.glass)
      }
    }
  }
}

struct PullCardBody: View {
  let activity: Activity
  let pull: PullBody
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    VStack(alignment: .leading, spacing: 10) {
      Text(pull.title).fontWeight(.semibold).lineLimit(2)
      HStack(spacing: 6) {
        Text(shortName(pull.repo))
        if let branch = pull.branch { Text("· \(branch)") }
        if let author = pull.author { Text("· \(author)") }
      }
      .foregroundStyle(Theme.secondary)
      HStack(spacing: 8) {
        Button { app.open(.pull(url: pull.url)); controller.close() } label: { Label("Open", systemImage: "arrow.triangle.pull") }
          .buttonStyle(.glassProminent)
        Button { app.open(.web(url: pull.url)) } label: { Label("Open on GitHub", systemImage: "arrow.up.forward.app") }
          .buttonStyle(.glass)
      }
    }
  }
}
