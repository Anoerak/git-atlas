import SwiftUI

// A colour for text or an icon inside a table row. The system paints a selected row with the accent colour, where a fixed grey or a
// dark text has no contrast, so on a selected row it turns white.
struct RowInk: ViewModifier {
  let color: Color
  let onSelection: Double
  @Environment(\.backgroundProminence) private var prominence

  func body(content: Content) -> some View {
    content.foregroundStyle(prominence == .increased ? Color.white.opacity(onSelection) : color)
  }
}

extension View {
  func rowInk(_ color: Color, onSelection: Double = 0.88) -> some View { modifier(RowInk(color: color, onSelection: onSelection)) }
}
