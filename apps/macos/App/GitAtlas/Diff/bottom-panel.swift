import AppKit
import SwiftUI

// The content with a panel under it that the user drags taller or shorter. The height is remembered.
struct BottomPanel<Content: View, Panel: View>: View {
  let isOpen: Bool
  let content: Content
  let panel: Panel
  @AppStorage private var height: Double
  @State private var drag: CGFloat = 0

  // Each kind of panel remembers its own height: a diff is short, a pull request's conversation wants room.
  init(isOpen: Bool, key: String = StoreKey.diffPanelHeight, standard: Double = 320, @ViewBuilder content: () -> Content, @ViewBuilder panel: () -> Panel) {
    self.isOpen = isOpen
    self.content = content()
    self.panel = panel()
    _height = AppStorage(wrappedValue: standard, key, store: AppDefaults.store)
  }

  var body: some View {
    GeometryReader { geo in
      let limit = max(160, geo.size.height - 200)
      let shown = min(max(160, height - drag), limit)
      VStack(spacing: 0) {
        content.frame(maxWidth: .infinity, maxHeight: .infinity)
        if isOpen {
          handle(limit: limit)
          panel.frame(height: shown)
        }
      }
    }
  }

  private func handle(limit: CGFloat) -> some View {
    Rectangle().fill(.bar).frame(height: 7)
      .overlay(alignment: .top) { Divider() }
      .overlay { Capsule().fill(Theme.faint).frame(width: 34, height: 3) }
      .contentShape(Rectangle())
      .onHover { inside in if inside { NSCursor.resizeUpDown.push() } else { NSCursor.pop() } }
      .gesture(
        DragGesture(minimumDistance: 1, coordinateSpace: .global)
          .onChanged { drag = $0.translation.height }
          .onEnded { value in
            height = min(max(160, height - value.translation.height), limit)
            drag = 0
          }
      )
      .accessibilityLabel("Resize the panel")
  }
}
