import GitAtlasKit
import SwiftUI

func tintColor(_ tint: ActivityTint) -> Color {
  switch tint {
  case .alert: Theme.failing
  case .running: Theme.running
  case .info: Theme.accent
  case .success: Theme.passing
  }
}

// One activity in a flank of the resting notch: its symbol, and its count when the flank has room for it.
struct ActivityFlank: View {
  let activity: Activity
  var showCount = false

  var body: some View {
    HStack(spacing: 4) {
      Image(systemName: activity.symbol)
        .font(.system(size: 13, weight: .semibold))
        .foregroundStyle(tintColor(activity.tint))
        .symbolEffect(.pulse, isActive: activity.tint == .running)
      if showCount, let count = activity.count { FlankCount(activity: activity, count: count) }
    }
    .help("\(activity.title): \(activity.subtitle)")
  }
}

struct FlankCount: View {
  let activity: Activity
  let count: String

  var body: some View {
    Text(count)
      .font(.system(size: 12.5, weight: .bold).monospacedDigit())
      .foregroundStyle(activity.tint == .alert ? Theme.failing : .white)
      .lineLimit(1).fixedSize()
      .help("\(activity.title): \(activity.subtitle)")
  }
}
