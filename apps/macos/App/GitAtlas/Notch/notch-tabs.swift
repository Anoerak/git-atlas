import SwiftUI

// The four tabs, each with the number that matters. The selected one is a glass capsule.
struct NotchTabs: View {
  let model: NotchModel
  @Environment(AppModel.self) private var app

  var body: some View {
    GlassEffectContainer(spacing: 4) {
      HStack(spacing: 2) {
        ForEach(NotchTab.allCases) { tab in
          Button { model.tab = tab } label: {
            HStack(spacing: 6) {
              Text(tab.rawValue).foregroundStyle(model.tab == tab ? .white : Theme.secondary)
              if let badge = badge(tab) { Text("\(badge.count)").font(.system(size: 10.5, weight: .semibold)).foregroundStyle(badge.text).padding(.horizontal, 4).frame(minWidth: 17, minHeight: 16).background(badge.fill, in: Capsule()) }
            }
            .padding(.horizontal, 11).frame(height: 26)
            .contentShape(Capsule())
          }
          .buttonStyle(.plain)
          .glassEffect(model.tab == tab ? .regular.interactive() : .identity, in: Capsule())
          .help(help(tab))
        }
      }
    }
    .frame(maxWidth: .infinity, alignment: .leading).padding(.leading, 12)
  }

  private func help(_ tab: NotchTab) -> String {
    switch tab {
    case .graph: "The commit graph of the repository"
    case .changes: "Working changes and the commit box" + count(app.current?.changeCount ?? 0, "file with changes", "files with changes")
    case .pulls: "Review requests and your pull requests" + count(app.github.isSignedIn ? app.github.summary.needYou : 0, "needs you", "need you")
    case .inbox: "Unread GitHub notifications" + count(app.github.isSignedIn ? app.github.unreadCount : 0, "unread", "unread")
    }
  }

  private func count(_ number: Int, _ one: String, _ many: String) -> String { number == 0 ? "" : ": \(number) \(number == 1 ? one : many)" }

  private struct Badge {
    var count: Int
    var fill: Color
    var text: Color
  }

  private func badge(_ tab: NotchTab) -> Badge? {
    let count: Int
    switch tab {
    case .graph: return nil
    case .changes: count = app.current?.changeCount ?? 0
    case .pulls: count = app.github.isSignedIn ? app.github.summary.needYou : 0
    case .inbox: count = app.github.isSignedIn ? app.github.unreadCount : 0
    }
    guard count > 0 else { return nil }
    return tab == .pulls ? Badge(count: count, fill: Theme.running, text: Color(hex: 0x1a1200)) : Badge(count: count, fill: Theme.accent, text: .white)
  }
}
