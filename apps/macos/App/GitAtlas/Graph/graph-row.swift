import GitAtlasKit
import SwiftUI

// Column widths shared by the header and the rows.
enum GraphColumns {
  static let author: CGFloat = 74
  static let hash: CGFloat = 56
  static let date: CGFloat = 76
  static let avatar: CGFloat = 18
}

struct GraphRowView: View {
  let repo: RepoModel
  let row: GraphRow
  let laneCount: Int
  let selected: Bool
  let geometry: LaneGeometry
  // The notch has less room: the author's initials stay, the name and the hash go.
  var compact = false
  // The branch kept in focus: the commits that are not its own fade.
  var focus: BranchFocus?

  private var isWip: Bool { row.wip != nil }
  private var faded: Bool { focus.map { !$0.lights(row.hash) } ?? false }
  private var fade: Double { faded ? 0.32 : 1 }

  private var subject: some View {
    HStack(spacing: 6) {
      if let wip = row.wip { ChangesBadge(count: wip.staged + wip.changed + wip.untracked) }
      ForEach(Array(row.badges.enumerated()), id: \.offset) { _, badge in
        BadgeView(badge: badge, laneColor: LanePalette.adaptive[row.lane.color % LanePalette.adaptive.count])
          .contextMenu { BadgeMenu(repo: repo, badge: badge) }
      }
      Text(isWip ? String(localized: "Uncommitted changes") : row.subject)
        .lineLimit(1).truncationMode(.tail)
        .foregroundStyle(isWip ? Theme.secondary : Theme.text)
    }
  }

  var body: some View {
    HStack(spacing: 8) {
      LaneCell(row: row, geometry: geometry, laneCount: laneCount, focus: focus?.lanes, fadeNode: faded)
      // In an overlay, so long badges are clipped instead of pushing the columns after the subject out of line.
      Color.clear.frame(maxWidth: .infinity).overlay(alignment: .leading) { subject }.clipped().opacity(fade)
      CommitAvatar(name: row.authorName, key: row.avatar).opacity(isWip ? 0 : fade)
      if !compact {
        Text(isWip ? "" : Format.shortName(row.authorName))
          .font(.system(size: 12)).foregroundStyle(Theme.ink(0.62)).lineLimit(1)
          .frame(width: GraphColumns.author, alignment: .leading).opacity(fade)
        Text(isWip ? "" : shortHash(row.hash))
          .font(.system(size: 11.5, design: .monospaced)).foregroundStyle(Theme.ink(0.45))
          .frame(width: GraphColumns.hash, alignment: .leading).opacity(fade)
      }
      Text(isWip ? String(localized: "now") : Format.age(row.authorTime))
        .font(.system(size: 11.5)).foregroundStyle(Theme.ink(0.5))
        .frame(width: GraphColumns.date, alignment: .trailing).opacity(fade)
    }
    .padding(.trailing, 12)
    .frame(height: geometry.rowHeight)
    .background(selected ? Theme.rowSelected : .clear, ignoresSafeAreaEdges: [])
    .overlay(alignment: .leading) { if selected { Theme.accent.frame(width: 2) } }
    .contentShape(Rectangle())
  }
}
