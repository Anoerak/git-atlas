import SwiftUI

// A card that rises when the pointer has rested on a view for the card delay and goes when it leaves, so details are one hover away.
// It stays while the pointer is on it, so its text can be read, and a click or a scroll closes it.
private struct HoverCardModifier<Card: View>: ViewModifier {
  @AppStorage(StoreKey.hoverCards, store: AppDefaults.store) private var enabled = true
  @AppStorage(StoreKey.hoverDelay, store: AppDefaults.store) private var delay = 500
  let active: Bool
  let show: Bool
  // In a list at the window's edge the card goes beside the row, not below it.
  let sideways: Bool
  let card: () -> Card
  @State private var shown = false
  @State private var overCard = false
  @State private var pending: Task<Void, Never>?
  @State private var size = CGSize.zero
  @State private var point = CGPoint.zero
  @State private var anchor = CGRect.zero

  func body(content: Content) -> some View {
    content
      .onGeometryChange(for: CGSize.self, of: \.size) { size = $0 }
      .onContinuousHover { phase in
        switch phase {
        case .active(let location):
          point = location
          arm()
        case .ended: leave()
        }
      }
      .onChange(of: show, initial: true) { _, on in
        guard on else { return }
        anchor = sideways ? edgeAnchor : CGRect(x: 200, y: 0, width: 1, height: size.height)
        shown = true
      }
      .simultaneousGesture(TapGesture().onEnded { close() })
      .onScrollPhaseChange { _, phase in if phase != .idle { close() } }
      .popover(isPresented: $shown, attachmentAnchor: .rect(.rect(anchor)), arrowEdge: sideways ? .trailing : .bottom) {
        card().onHover { inside in
          overCard = inside
          if inside { pending?.cancel() } else { leave() }
        }
      }
  }

  private var edgeAnchor: CGRect { CGRect(x: size.width - 1, y: 0, width: 1, height: size.height) }

  // The card waits for the pointer to rest: every move starts the wait again, until the card is up.
  private func arm() {
    guard enabled, active else { return }
    pending?.cancel()
    if shown { return }
    pending = Task {
      try? await Task.sleep(for: .milliseconds(delay))
      guard !Task.isCancelled else { return }
      anchor = sideways ? edgeAnchor : CGRect(x: point.x, y: 0, width: 1, height: size.height)
      shown = true
    }
  }

  private func leave() {
    pending?.cancel()
    pending = Task {
      try? await Task.sleep(for: .milliseconds(shown ? 250 : 0))
      if !Task.isCancelled && !overCard { shown = false }
    }
  }

  private func close() {
    pending?.cancel()
    shown = false
    overCard = false
  }
}

extension View {
  // `show` raises the card without a hover; a debug launch option uses it to capture one.
  func hoverCard<Card: View>(active: Bool = true, show: Bool = false, sideways: Bool = false, @ViewBuilder _ card: @escaping () -> Card) -> some View {
    modifier(HoverCardModifier(active: active, show: show, sideways: sideways, card: card))
  }
}
