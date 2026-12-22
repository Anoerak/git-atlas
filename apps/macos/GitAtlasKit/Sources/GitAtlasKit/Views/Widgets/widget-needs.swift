import SwiftUI
import WidgetKit

public struct NeedsSmallView: View {
  var snapshot: WidgetSnapshot
  var now: Date
  public init(snapshot: WidgetSnapshot, now: Date) { self.snapshot = snapshot; self.now = now }

  public var body: some View {
    if !snapshot.signedIn {
      WidgetEmpty(symbol: "person.crop.circle.badge.questionmark", title: "Not signed in", detail: "Open Git Atlas to sign in to GitHub.")
    } else {
      VStack(alignment: .leading, spacing: 4) {
        WidgetHeader(symbol: "arrow.triangle.pull", title: "Needs you")
        Text("\(snapshot.needs.total)").font(.system(size: 38, weight: .bold)).monospacedDigit().widgetAccentable()
        if snapshot.needs.total == 0 {
          Text("Nothing is waiting on you.").font(.system(size: 11)).foregroundStyle(.secondary)
        } else {
          VStack(alignment: .leading, spacing: 2) {
            row("clock", WidgetInk.running, snapshot.needs.reviews, "review")
            row("xmark.circle", WidgetInk.failing, snapshot.needs.failing, "failing")
            row("text.bubble", .secondary, snapshot.needs.changesRequested, "changes requested")
          }
        }
        Spacer(minLength: 0)
        Text(updatedText(snapshot, now: now)).font(.system(size: 10)).foregroundStyle(.tertiary)
      }
    }
  }

  @ViewBuilder private func row(_ symbol: String, _ tint: Color, _ count: Int, _ noun: String) -> some View {
    if count > 0 {
      HStack(spacing: 5) {
        Image(systemName: symbol).foregroundStyle(tint).frame(width: 12)
        Text("\(count) \(noun)\(noun == "review" && count != 1 ? "s" : "")")
      }.font(.system(size: 11))
    }
  }
}
