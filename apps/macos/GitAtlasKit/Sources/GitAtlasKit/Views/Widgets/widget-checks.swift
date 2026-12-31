import SwiftUI
import WidgetKit

private func running(_ checks: WidgetChecks) -> WidgetCheck? { checks.rows.first { $0.state == .running } }

public struct ChecksSmallView: View {
  var checks: WidgetChecks?
  var now: Date
  public init(checks: WidgetChecks?, now: Date) { self.checks = checks; self.now = now }

  public var body: some View {
    if let checks, let progress = checksProgress(checks.counts) {
      VStack(spacing: 5) {
        WidgetHeader(symbol: "play", title: String(localized: "#\(String(checks.number)) checks", bundle: .module))
        ProgressRing(done: progress.done, total: progress.total, failing: (checks.counts?.failed ?? 0) > 0, line: 6).frame(width: 62, height: 62)
        if let current = running(checks) {
          HStack(spacing: 4) {
            Text(current.name).lineLimit(1)
            if let time = current.duration(now: now) { Text(time).foregroundStyle(.secondary).monospacedDigit() }
          }.font(.system(size: 11))
        }
        Text(shortRepoName(checks.repo)).font(.system(size: 10.5)).foregroundStyle(.secondary)
      }
    } else {
      WidgetEmpty(symbol: "checkmark.circle", title: String(localized: "No checks running", bundle: .module), detail: String(localized: "A pull request of yours with running checks shows up here.", bundle: .module))
    }
  }
}

public struct ChecksMediumView: View {
  var checks: WidgetChecks?
  var now: Date
  public init(checks: WidgetChecks?, now: Date) { self.checks = checks; self.now = now }

  public var body: some View {
    if let checks, let progress = checksProgress(checks.counts) {
      HStack(alignment: .center, spacing: 14) {
        VStack(spacing: 4) {
          ProgressRing(done: progress.done, total: progress.total, failing: (checks.counts?.failed ?? 0) > 0, line: 7).frame(width: 72, height: 72)
          if let current = running(checks), let time = current.duration(now: now) { Text(time).font(.system(size: 11)).foregroundStyle(.secondary).monospacedDigit() }
        }
        VStack(alignment: .leading, spacing: 3) {
          WidgetHeader(symbol: "play", title: String(localized: "#\(String(checks.number)) checks", bundle: .module))
          Text(checks.title).font(.system(size: 10.5)).foregroundStyle(.secondary).lineLimit(1)
          VStack(alignment: .leading, spacing: 3) {
            ForEach(checks.rows.prefix(6)) { row in
              HStack(spacing: 5) {
                CheckItemGlyph(row.state).frame(width: 13)
                Text(row.name).lineLimit(1)
                Spacer(minLength: 2)
                Text(row.state == .queued ? String(localized: "queued", bundle: .module) : (row.duration(now: now) ?? "")).foregroundStyle(.secondary).monospacedDigit()
              }.font(.system(size: 11))
            }
          }.padding(.top, 2)
          Spacer(minLength: 0)
        }
      }
    } else {
      WidgetEmpty(symbol: "checkmark.circle", title: String(localized: "No checks running", bundle: .module), detail: String(localized: "A pull request of yours with running checks shows up here.", bundle: .module))
    }
  }
}

func shortRepoName(_ repo: String) -> String { repo.split(separator: "/").last.map(String.init) ?? repo }
