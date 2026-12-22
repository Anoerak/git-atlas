import GitAtlasKit
import SwiftUI

// The activities in the open panel, above the tabs: one line each, and a click opens its card.
struct NotchActivityStrip: View {
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    let items = Array(app.activity.current.prefix(2))
    if !items.isEmpty && AppDefaults.activitiesIn != .menuBar {
      VStack(spacing: 2) {
        ForEach(items) { item in
          Button { controller.showCard(item.id) } label: { row(item) }
            .buttonStyle(.plain)
            .help("\(item.title): \(item.subtitle). Click for details.")
        }
      }
      .padding(.bottom, 6)
    }
  }

  private func row(_ item: Activity) -> some View {
    HStack(spacing: 8) {
      Image(systemName: item.symbol).foregroundStyle(tintColor(item.tint)).frame(width: 18)
      Text(item.title).fontWeight(.semibold).foregroundStyle(Theme.strong)
      Text("\(item.repoName) · \(item.subtitle)").foregroundStyle(Theme.secondary).lineLimit(1)
      Spacer(minLength: 8)
      if let count = item.count { Text(count).fontWeight(.bold).monospacedDigit().foregroundStyle(item.tint == .alert ? Theme.failing : Theme.strong).lineLimit(1).fixedSize() }
      Image(systemName: "chevron.right").font(.system(size: 10, weight: .semibold)).foregroundStyle(Theme.faint)
    }
    .padding(.horizontal, 10)
    .frame(height: 28)
    .background(Theme.chipSoft, in: .rect(cornerRadius: 8))
    .contentShape(.rect)
  }
}
