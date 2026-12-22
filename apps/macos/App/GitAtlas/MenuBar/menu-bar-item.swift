import SwiftUI

// The menu bar item: the way back into the app, and on a display without a drawn notch the whole notch content as a popover.
struct MenuBarContent: View {
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    NotchOpenView(model: controller.model, controller: controller, inMenuBar: true)
      .frame(width: 660, height: 420)
      .background(.black)
      .environment(\.colorScheme, .dark)
  }
}

struct MenuBarLabel: View {
  @Environment(AppModel.self) private var app

  var body: some View {
    let waiting = app.github.isSignedIn ? app.github.attention.total : 0
    // An activity takes the item over, so one that has no notch to show it still has somewhere to be seen.
    let item = app.activity.current.first
    HStack(spacing: 3) {
      if let symbol = item?.symbol { Image(systemName: symbol) } else { Image("MenuBarGlyph") }
      if let count = item?.count { Text(count) } else if item == nil, waiting > 0 { Text("\(waiting)") }
    }
    .help(item.map { "\($0.title): \($0.subtitle)" } ?? "Git Atlas")
  }
}
