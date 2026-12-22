import GitAtlasKit
import SwiftUI

// A branch, tag or stash name beside a commit: the head filled, tags gold, stashes dashed, other branches in their lane's colour.
struct BadgeView: View {
  let badge: RefBadge
  let laneColor: Color

  private var icon: String {
    switch badge.kind {
    case .head, .local: "arrow.triangle.branch"
    case .remote: "cloud"
    case .tag: "tag"
    case .stash: "archivebox"
    }
  }

  private var foreground: Color {
    switch badge.kind {
    case .head: .white
    case .tag: Theme.tag
    case .stash: Theme.ink(0.6)
    case .remote: Theme.ink(0.7)
    case .local: laneColor
    }
  }

  private var border: Color {
    switch badge.kind {
    case .head: Theme.accent
    case .tag: Theme.tag.opacity(0.45)
    case .stash: Theme.ink(0.3)
    case .remote: Theme.ink(0.55)
    case .local: laneColor.opacity(0.4)
    }
  }

  private var fill: Color {
    switch badge.kind {
    case .head: Theme.accent
    case .local: laneColor.opacity(0.12)
    default: .clear
    }
  }

  var body: some View {
    HStack(spacing: 4) {
      Image(systemName: icon).font(.system(size: 9, weight: .semibold))
      MarqueeText(text: badge.label, truncation: .middle, maxWidth: 240)
      if badge.both { Image(systemName: "cloud").font(.system(size: 9, weight: .semibold)) }
    }
    .font(.system(size: 11, weight: .semibold))
    .lineLimit(1).fixedSize()
    .foregroundStyle(foreground)
    .padding(.horizontal, 6).frame(height: 18)
    .background(fill, in: RoundedRectangle(cornerRadius: 5))
    .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(border, style: StrokeStyle(lineWidth: 1, dash: badge.kind == .stash ? [3, 2] : [])))
  }
}

// "6 changes" on the uncommitted row.
struct ChangesBadge: View {
  let count: Int

  var body: some View {
    Text(Format.plural(count, "change"))
      .font(.system(size: 11, weight: .semibold)).lineLimit(1).fixedSize()
      .foregroundStyle(Theme.ink(0.7))
      .padding(.horizontal, 6).frame(height: 18)
      .overlay(RoundedRectangle(cornerRadius: 5).strokeBorder(Theme.ink(0.3), style: StrokeStyle(lineWidth: 1, dash: [3, 2])))
  }
}
