import SwiftUI

// One line that is cut with an ellipsis at rest. While the pointer is over it, it shows the whole text and rolls sideways to the end,
// then rolls back. It takes the width its text needs, up to what the parent allows, like a plain Text does.
struct MarqueeText: View {
  let text: String
  var truncation: Text.TruncationMode = .tail
  // The widest it may be; wider text is cut and rolls on hover. Without it the parent's width decides.
  var maxWidth: CGFloat?
  @State private var rolling = MarqueeText.startsRolling
  @State private var hovering = false
  @State private var offset: CGFloat = 0
  @State private var fullWidth: CGFloat = 0
  @State private var shownWidth: CGFloat = 0

  private var overflow: CGFloat { max(0, fullWidth - shownWidth) }
  private var limit: CGFloat? { maxWidth.flatMap { fullWidth > 0 ? min(fullWidth, $0) : nil } }

  var body: some View {
    Text(text).lineLimit(1).truncationMode(truncation)
      .opacity(rolling ? 0 : 1)
      .frame(width: limit, alignment: .leading)
      .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { shownWidth = $0 }
      .background(alignment: .leading) { Text(text).lineLimit(1).fixedSize().opacity(0).onGeometryChange(for: CGFloat.self) { $0.size.width } action: { fullWidth = $0 } }
      .overlay(alignment: .leading) {
        if rolling { Text(text).lineLimit(1).fixedSize().offset(x: offset) }
      }
      .clipped()
      .contentShape(Rectangle())
      .onHover { inside in
        hovering = inside
        inside ? roll() : back()
      }
      .accessibilityLabel(text)
      .task {
        guard rolling else { return }
        try? await Task.sleep(for: .milliseconds(600))
        roll()
      }
  }

  private func roll() {
    guard overflow > 0 || Self.startsRolling else { return }
    rolling = true
    // About 45 points a second, and never so fast that it cannot be read.
    withAnimation(.linear(duration: max(0.8, Double(overflow) / 45)).delay(0.35)) { offset = -overflow }
  }

  private func back() {
    guard rolling else { return }
    withAnimation(.easeOut(duration: 0.35)) { offset = 0 }
    Task {
      try? await Task.sleep(for: .milliseconds(380))
      if !hovering { rolling = false }
    }
  }

  // A debug build can start in the rolling state, to look at it without a pointer.
  private static var startsRolling: Bool {
    #if DEBUG
    ProcessInfo.processInfo.environment["GITATLAS_ROLL"] != nil
    #else
    false
    #endif
  }
}
