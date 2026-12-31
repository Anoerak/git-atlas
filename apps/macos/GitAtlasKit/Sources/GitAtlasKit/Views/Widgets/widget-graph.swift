import SwiftUI
import WidgetKit

public struct GraphLargeView: View {
  var repo: WidgetRepo?
  var snapshot: WidgetSnapshot
  var now: Date
  public init(repo: WidgetRepo?, snapshot: WidgetSnapshot, now: Date) { self.repo = repo; self.snapshot = snapshot; self.now = now }

  private let geometry = LaneGeometry(rowHeight: 24, laneWidth: 13, padding: 4)

  public var body: some View {
    if let repo {
      VStack(alignment: .leading, spacing: 4) {
        WidgetHeader(symbol: "arrow.triangle.branch", title: repo.name, trailing: fetchedText(repo, now: now))
        status(repo)
        VStack(alignment: .leading, spacing: 0) {
          ForEach(Array(shown(repo).enumerated()), id: \.offset) { _, row in
            WidgetLink(URL(string: "gitatlas://graph?path=\(repo.path.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? "")")!) {
              graphRow(row, repo: repo)
            }
          }
        }
        if snapshot.signedIn && !snapshot.pulls.isEmpty {
          WidgetHeader(symbol: "arrow.triangle.pull", title: String(localized: "Needs you", bundle: .module)).padding(.top, 4)
          VStack(alignment: .leading, spacing: 5) {
            ForEach(snapshot.pulls.prefix(3)) { pull in WidgetPullRow(pull: pull, now: now, size: 11.5) }
          }
        }
        Spacer(minLength: 0)
      }
    } else {
      WidgetEmpty(symbol: "arrow.triangle.branch", title: String(localized: "No repository", bundle: .module), detail: String(localized: "Open Git Atlas and add one.", bundle: .module))
    }
  }

  private func shown(_ repo: WidgetRepo) -> [GraphRow] { Array(repo.rows.prefix(7)) }

  // Only the lanes the rows shown use, so the subjects start next to the graph and not after every lane of the whole history.
  private func lanes(_ repo: WidgetRepo) -> Int {
    let columns = shown(repo).flatMap { row in [row.lane.column] + row.lane.segments.flatMap { [$0.from, $0.to] } }
    return (columns.max() ?? 0) + 1
  }

  private func status(_ repo: WidgetRepo) -> some View {
    HStack(spacing: 5) {
      Text(repo.branch ?? String(localized: "detached", bundle: .module)).fontWeight(.bold)
      Text("·").foregroundStyle(.secondary)
      Text(repo.changes == 0 ? String(localized: "clean", bundle: .module) : String(localized: "\(repo.changes) changes", bundle: .module)).foregroundStyle(.secondary)
      if let number = repo.prNumber {
        Text("·").foregroundStyle(.secondary)
        Text(verbatim: "#\(number)").fontWeight(.bold)
        if let progress = checksProgress(repo.prChecks) { Text("\(progress.done)/\(progress.total)").foregroundStyle(WidgetInk.running).monospacedDigit() }
      }
    }.font(.system(size: 11.5)).lineLimit(1)
  }

  // A widget cannot scroll or roll a long name, so it is cut in the middle, where the start and the end both say something.
  private func middleCut(_ text: String, limit: Int) -> String {
    guard text.count > limit else { return text }
    let head = (limit - 1) / 2 + (limit - 1) % 2
    return String(text.prefix(head)) + "…" + String(text.suffix(limit - 1 - head))
  }

  private func graphRow(_ row: GraphRow, repo: WidgetRepo) -> some View {
    HStack(spacing: 4) {
      LaneCell(row: row, geometry: geometry, laneCount: lanes(repo))
      if row.wip != nil {
        Text("Uncommitted changes", bundle: .module).font(.system(size: 11.5)).foregroundStyle(.secondary).lineLimit(1)
        Spacer(minLength: 2)
        Text("now", bundle: .module).font(.system(size: 10.5)).foregroundStyle(.tertiary)
      } else {
        if let badge = row.badges.first, badge.label == repo.branch {
          Text(middleCut(badge.label, limit: 22)).font(.system(size: 10, weight: .semibold)).foregroundStyle(.white).fixedSize().padding(.horizontal, 5).padding(.vertical, 1)
            .background(WidgetInk.accent, in: RoundedRectangle(cornerRadius: 4)).widgetAccentable()
        }
        Text(row.subject).font(.system(size: 11.5)).lineLimit(1)
        Spacer(minLength: 2)
        InitialsDot(row.authorName, size: 15)
        Text(formatAge(isoTime(row.authorTime), now: now)).font(.system(size: 10.5)).foregroundStyle(.secondary).frame(width: 26, alignment: .trailing)
      }
    }.frame(height: geometry.rowHeight)
  }
}

func isoTime(_ epoch: Int) -> String {
  ISO8601DateFormatter().string(from: Date(timeIntervalSince1970: Double(epoch)))
}
