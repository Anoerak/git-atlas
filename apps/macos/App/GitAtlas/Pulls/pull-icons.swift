import GitAtlasKit
import SwiftUI

private let mergedColor = Theme.merged

// Where a pull request is in its life: the icon at the start of a row.
struct StateIcon: View {
  let state: PrState

  var body: some View {
    Image(systemName: symbol).rowInk(color, onSelection: 1).font(.system(size: 12.5)).frame(width: 18)
  }

  private var symbol: String {
    switch state {
    case .draft: "arrow.triangle.branch"
    case .waiting: "clock"
    case .changesRequested: "minus.square"
    case .approved: "checkmark"
    case .open: "arrow.triangle.pull"
    }
  }

  private var color: Color {
    switch state {
    case .draft, .open: Theme.muted
    case .waiting, .changesRequested: Theme.running
    case .approved: Theme.passing
    }
  }
}

// The state of a pull request that has been looked at: merged and closed are not in the search result.
struct DetailStateIcon: View {
  let detail: PullRequestDetail

  var body: some View {
    switch detail.state {
    case .merged: Image(systemName: "arrow.triangle.merge").foregroundStyle(mergedColor).frame(width: 18)
    case .closed: Image(systemName: "xmark.circle").foregroundStyle(Theme.failing).frame(width: 18)
    case .open: StateIcon(state: detail.isDraft ? .draft : .open)
    }
  }
}

// The CI result of a pull request as an icon and how many checks are in that state, such as 1/5 failed.
struct ChecksBadge: View {
  let pr: PullRequest

  var body: some View {
    HStack(spacing: 5) {
      Image(systemName: symbol).rowInk(color, onSelection: 1).font(.system(size: 12.5))
      if let text { Text(text).rowInk(color, onSelection: 1) }
    }
  }

  private var symbol: String {
    switch pr.checks {
    case .success: "checkmark.circle"
    case .failure: "xmark.circle"
    case .pending: "circle.dotted"
    case .none: "circle.dotted"
    }
  }

  private var color: Color {
    switch pr.checks {
    case .success: Theme.passing
    case .failure: Theme.failing
    case .pending: Theme.running
    case .none: Theme.muted
    }
  }

  private var text: String? {
    guard let counts = pr.checkCounts else { return nil }
    let total = counts.passed + counts.failed + counts.pending
    guard total > 0 else { return nil }
    switch pr.checks {
    case .success: return "\(counts.passed)/\(total)"
    case .failure: return "\(counts.failed)/\(total)"
    case .pending: return "\(counts.pending)/\(total)"
    case .none: return nil
    }
  }
}

struct CheckStatusIcon: View {
  let status: CheckStatus

  var body: some View {
    switch status {
    case .passed: Image(systemName: "checkmark.circle").foregroundStyle(Theme.passing)
    case .failed: Image(systemName: "xmark.circle").foregroundStyle(Theme.failing)
    case .running: Image(systemName: "circle.dotted.circle").foregroundStyle(Theme.running)
    case .queued: Image(systemName: "circle.dotted").foregroundStyle(Theme.muted)
    }
  }
}

extension PrState {
  // The short word of the review column.
  var short: String {
    switch self {
    case .draft: String(localized: "Draft")
    case .waiting: String(localized: "Waiting")
    case .changesRequested: String(localized: "review.changes.short", defaultValue: "Changes")
    case .approved: String(localized: "Approved")
    case .open: String(localized: "state.open", defaultValue: "Open")
    }
  }

  var tint: Color {
    switch self {
    case .draft, .open: Theme.muted
    case .waiting, .changesRequested: Theme.running
    case .approved: Theme.passing
    }
  }
}
