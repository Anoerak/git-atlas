import SwiftUI
import WidgetKit

private func reviewWord(_ state: ReviewState?) -> String {
  switch state {
  case .approved: "approved"
  case .changesRequested: "changes"
  case .required: "waiting"
  default: "open"
  }
}

public struct BranchSmallView: View {
  var repo: WidgetRepo?
  public init(repo: WidgetRepo?) { self.repo = repo }

  public var body: some View {
    if let repo {
      VStack(alignment: .leading, spacing: 5) {
        WidgetHeader(symbol: "arrow.triangle.branch", title: repo.name)
        Text(repo.branch ?? "detached").font(.system(size: 15, weight: .bold)).lineLimit(2).minimumScaleFactor(0.8)
        HStack(spacing: 6) {
          if repo.ahead > 0 { Label("\(repo.ahead)", systemImage: "arrow.up").labelStyle(.titleAndIcon).foregroundStyle(WidgetInk.accent).widgetAccentable() }
          if repo.behind > 0 { Label("\(repo.behind)", systemImage: "arrow.down").foregroundStyle(WidgetInk.running) }
          Text(repo.changes == 0 ? "clean" : "\(repo.changes) change\(repo.changes == 1 ? "" : "s")").foregroundStyle(.secondary)
        }.font(.system(size: 12, weight: .medium))
        Spacer(minLength: 0)
        if let number = repo.prNumber {
          HStack(spacing: 5) {
            Text("#\(number)").foregroundStyle(.secondary)
            if let progress = checksProgress(repo.prChecks) {
              Image(systemName: "circle.dotted").foregroundStyle(WidgetInk.running)
              Text("\(progress.done)/\(progress.total)").foregroundStyle(WidgetInk.running).monospacedDigit()
            }
          }.font(.system(size: 11, weight: .medium))
        }
      }
    } else {
      WidgetEmpty(symbol: "arrow.triangle.branch", title: "No repository", detail: "Open Git Atlas and add one.")
    }
  }
}

public struct BranchMediumView: View {
  var repo: WidgetRepo?
  var now: Date
  public init(repo: WidgetRepo?, now: Date) { self.repo = repo; self.now = now }

  public var body: some View {
    if let repo {
      VStack(alignment: .leading, spacing: 8) {
        WidgetHeader(symbol: "arrow.triangle.branch", title: repo.name, trailing: fetchedText(repo, now: now))
        Text(repo.branch ?? "detached").font(.system(size: 18, weight: .bold)).lineLimit(1)
        HStack(spacing: 6) {
          tile(repo.ahead > 0 ? "↑\(repo.ahead)" : "0", repo.ahead > 0 ? "ahead of origin" : "in sync", accented: repo.ahead > 0)
          tile("\(repo.changes)", "\(repo.staged) staged")
          if let number = repo.prNumber { tile("#\(number)", reviewWord(repo.prReview)) } else { tile("none", "no pull request") }
          if let progress = checksProgress(repo.prChecks) { tile("\(progress.done)/\(progress.total)", "checks running", tint: WidgetInk.running) } else { tile("-", "no checks") }
        }
        if let hash = repo.headHash {
          HStack(spacing: 6) {
            Text(String(hash.prefix(7))).font(.system(size: 10.5, design: .monospaced)).foregroundStyle(.secondary)
            Text(repo.headSubject ?? "").font(.system(size: 11)).foregroundStyle(.secondary).lineLimit(1)
          }
        }
      }
    } else {
      WidgetEmpty(symbol: "arrow.triangle.branch", title: "No repository", detail: "Open Git Atlas and add one.")
    }
  }

  private func tile(_ value: String, _ label: String, tint: Color? = nil, accented: Bool = false) -> some View {
    VStack(alignment: .leading, spacing: 1) {
      Text(value).font(.system(size: 16, weight: .bold)).foregroundStyle(tint ?? (accented ? WidgetInk.accent : Color.primary)).lineLimit(1).minimumScaleFactor(0.7)
        .widgetAccentable(accented)
      Text(label).font(.system(size: 9.5)).foregroundStyle(.secondary).lineLimit(2)
    }
    .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 7).padding(.vertical, 6)
    .background(.quaternary.opacity(0.6), in: RoundedRectangle(cornerRadius: 8))
  }
}
