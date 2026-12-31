import SwiftUI

// What the update check has to say, above the window's page.
struct UpdateBanner: View {
  let updates: Updates

  var body: some View {
    if updates.showsBanner {
      VStack(spacing: 0) {
        HStack(spacing: 10) {
          if updates.busy {
            ProgressView().controlSize(.small)
          } else {
            Image(systemName: "arrow.down.circle.fill").foregroundStyle(Theme.accent).accessibilityHidden(true)
          }
          Text(updates.status).lineLimit(2)
          Spacer(minLength: 8)
          UpdateActions(updates: updates)
          Button("Dismiss", systemImage: "xmark") { updates.dismiss() }.labelStyle(.iconOnly).buttonStyle(.plain)
        }
        .padding(.horizontal, 14).padding(.vertical, 7)
        .background(Theme.bar)
        Divider()
      }
    }
  }
}

// The buttons for what was found or fetched; in Settings also the one that looks again.
struct UpdateActions: View {
  let updates: Updates
  var offersCheck = false

  var body: some View {
    switch updates.state {
    case .found, .fetchFailed:
      Button("Open the release page") { updates.showPage() }
      Button("Download") { Task { await updates.download() } }.buttonStyle(.borderedProminent)
    case .fetched:
      Button("Show in Finder") { updates.showFile() }.buttonStyle(.borderedProminent)
    default:
      if offersCheck { Button("Check now") { Task { await updates.check(asked: true) } }.disabled(updates.busy) }
    }
  }
}
