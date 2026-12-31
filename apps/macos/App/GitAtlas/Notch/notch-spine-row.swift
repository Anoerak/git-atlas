import GitAtlasKit
import SwiftUI

// A graph row for the expanded state: the first lane sits exactly under the camera, so the history hangs from the notch.
// Age and badges are on the left of it, the author's initials and the subject on the right.
struct NotchSpineRow: View {
  let row: GraphRow
  let laneCount: Int
  let selected: Bool
  let geometry: LaneGeometry
  // The width the rows have, so the lane lands in the middle of it.
  let width: CGFloat

  private var isWip: Bool { row.wip != nil }
  private var leftWidth: CGFloat { width / 2 - geometry.laneX(0) }

  var body: some View {
    HStack(spacing: 0) {
      HStack(spacing: 8) {
        Text(isWip ? String(localized: "now") : Format.age(row.authorTime)).font(Theme.small).foregroundStyle(Theme.ink(0.5)).lineLimit(1).frame(width: 66, alignment: .leading)
        Color.clear.frame(maxWidth: .infinity).overlay(alignment: .trailing) { badges }.clipped()
      }
      .padding(.leading, 12).padding(.trailing, 8).frame(width: leftWidth)
      LaneCell(row: row, geometry: geometry, laneCount: laneCount)
      HStack(spacing: 8) {
        CommitAvatar(name: row.authorName, key: row.avatar).opacity(isWip ? 0 : 1)
        Text(isWip ? String(localized: "Uncommitted changes") : row.subject).lineLimit(1).foregroundStyle(isWip ? Theme.secondary : Theme.text)
      }
      .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, 6).padding(.trailing, 12)
    }
    .frame(height: geometry.rowHeight)
    .background(selected ? Theme.rowSelected : .clear)
    .overlay(alignment: .leading) { if selected { Theme.accent.frame(width: 2) } }
    .contentShape(Rectangle())
  }

  private var badges: some View {
    HStack(spacing: 6) {
      if let wip = row.wip { ChangesBadge(count: wip.staged + wip.changed + wip.untracked) }
      ForEach(Array(row.badges.enumerated()), id: \.offset) { _, badge in
        BadgeView(badge: badge, laneColor: LanePalette.adaptive[row.lane.color % LanePalette.adaptive.count])
      }
    }
  }
}
