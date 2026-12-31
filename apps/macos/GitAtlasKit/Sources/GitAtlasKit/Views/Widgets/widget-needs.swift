import SwiftUI
import WidgetKit

public struct NeedsSmallView: View {
  var snapshot: WidgetSnapshot
  var now: Date
  public init(snapshot: WidgetSnapshot, now: Date) { self.snapshot = snapshot; self.now = now }

  public var body: some View {
    if !snapshot.signedIn {
      WidgetEmpty(symbol: "person.crop.circle.badge.questionmark", title: String(localized: "Not signed in", bundle: .module), detail: String(localized: "Open Git Atlas to sign in to GitHub.", bundle: .module))
    } else {
      VStack(alignment: .leading, spacing: 4) {
        WidgetHeader(symbol: "arrow.triangle.pull", title: String(localized: "Needs you", bundle: .module))
        Text("\(snapshot.needs.total)").font(.system(size: 38, weight: .bold)).monospacedDigit().widgetAccentable()
        if snapshot.needs.total == 0 {
          Text("Nothing is waiting on you.", bundle: .module).font(.system(size: 11)).foregroundStyle(.secondary)
        } else {
          VStack(alignment: .leading, spacing: 2) {
            row("clock", WidgetInk.running, snapshot.needs.reviews, String(localized: "\(snapshot.needs.reviews) reviews", bundle: .module))
            row("xmark.circle", WidgetInk.failing, snapshot.needs.failing, String(localized: "\(snapshot.needs.failing) failing", bundle: .module))
            row("text.bubble", .secondary, snapshot.needs.changesRequested, String(localized: "\(snapshot.needs.changesRequested) with changes requested", bundle: .module))
          }
        }
        Spacer(minLength: 0)
        Text(updatedText(snapshot, now: now)).font(.system(size: 10)).foregroundStyle(.tertiary)
      }
    }
  }

  @ViewBuilder private func row(_ symbol: String, _ tint: Color, _ count: Int, _ text: String) -> some View {
    if count > 0 {
      HStack(spacing: 5) {
        Image(systemName: symbol).foregroundStyle(tint).frame(width: 12)
        Text(text)
      }.font(.system(size: 11))
    }
  }
}
