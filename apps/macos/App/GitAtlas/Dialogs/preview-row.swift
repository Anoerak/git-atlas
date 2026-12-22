import SwiftUI

enum PreviewTone { case ok, warn, plain, busy }

// One line of a dialog's "what would happen" list: an icon in the tone's colour, the text and a quieter note at the end.
struct PreviewRow: View {
  let tone: PreviewTone
  var symbol: String?
  let title: String
  var note = ""
  var mono = false

  private var color: Color {
    switch tone {
    case .ok: Theme.passing
    case .warn: Theme.running
    case .plain, .busy: Theme.muted
    }
  }

  private var defaultSymbol: String { tone == .ok ? "checkmark.circle.fill" : "exclamationmark.triangle.fill" }

  var body: some View {
    HStack(alignment: .firstTextBaseline, spacing: 8) {
      if tone == .busy { ProgressView().controlSize(.small) } else { Image(systemName: symbol ?? defaultSymbol).font(.system(size: symbol == "circle.fill" ? 5 : 11)).foregroundStyle(color).frame(width: 14) }
      Text(title).font(mono ? Theme.mono : Theme.base).foregroundStyle(Theme.text).fixedSize(horizontal: false, vertical: true)
      Spacer(minLength: 8)
      if !note.isEmpty { Text(note).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1) }
    }
    .padding(.horizontal, 12).padding(.vertical, 5)
    .accessibilityElement(children: .combine)
  }
}

// The rows of a dialog in one rounded block.
struct PreviewList<Content: View>: View {
  @ViewBuilder let content: Content

  var body: some View {
    VStack(alignment: .leading, spacing: 0) { content }
      .padding(.vertical, 4).frame(maxWidth: .infinity, alignment: .leading)
      .background(Theme.field, in: RoundedRectangle(cornerRadius: 10))
  }
}

// A choice with a title and a hint under it.
struct RadioRow: View {
  let title: String
  let hint: String
  let selected: Bool
  let action: () -> Void

  var body: some View {
    Button(action: action) {
      HStack(alignment: .top, spacing: 8) {
        Image(systemName: selected ? "largecircle.fill.circle" : "circle").foregroundStyle(selected ? Theme.accent : Theme.muted).padding(.top, 1)
        VStack(alignment: .leading, spacing: 1) {
          Text(title).font(Theme.base)
          Text(hint).font(Theme.small).foregroundStyle(Theme.secondary).fixedSize(horizontal: false, vertical: true)
        }
        Spacer(minLength: 0)
      }
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityAddTraits(selected ? .isSelected : [])
  }
}
