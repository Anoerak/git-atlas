import SwiftUI

// One part of a status line. It can be clicked to go to what it counts, and is underlined while the pointer is over it.
struct StatusSegment: View {
  let text: String
  var color: Color = .secondary
  var bold = false
  let help: String
  let action: () -> Void
  @State private var hovering = false

  var body: some View {
    Button(action: action) {
      Text(text).fontWeight(bold ? .semibold : .regular).foregroundStyle(color).underline(hovering)
    }
    .buttonStyle(.plain)
    .onHover { hovering = $0 }
    .pointerStyle(.link)
    .help(help)
  }
}
