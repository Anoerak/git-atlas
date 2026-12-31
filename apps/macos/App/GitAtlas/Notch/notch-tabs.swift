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
              Text(tab.title).foregroundStyle(model.tab == tab ? .white : Theme.secondary)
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
    case .graph: String(localized: "The commit graph of the repository")
    case .changes: tip(String(localized: "Working changes and the commit box"), app.current?.changeCount ?? 0) { String(localized: "\($0) files with changes") }
    case .pulls: tip(String(localized: "Review requests and your pull requests"), app.github.isSignedIn ? app.github.summary.needYou : 0) { String(localized: "\($0) need you") }
    case .inbox: tip(String(localized: "Unread GitHub notifications"), app.github.isSignedIn ? app.github.unreadCount : 0) { String(localized: "\($0) unread") }
    }
  }

  private func tip(_ what: String, _ number: Int, counted: (Int) -> String) -> String { number == 0 ? what : "\(what): \(counted(number))" }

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
