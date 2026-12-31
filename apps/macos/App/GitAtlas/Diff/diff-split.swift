import GitAtlasKit
import SwiftUI

// One row of the side by side layout: the old line on the left, the new one on the right, either empty when the other side has more.
struct SplitLineRow: View {
  let row: SplitRow

  var body: some View {
    HStack(alignment: .top, spacing: 0) {
      SplitHalf(line: row.left, number: row.left?.oldNumber, mark: row.left.flatMap { $0.kind == .removed ? .removed : nil })
      Rectangle().fill(Theme.chip).frame(width: 1)
      SplitHalf(line: row.right, number: row.right?.newNumber, mark: row.right.flatMap { $0.kind == .added ? .added : nil })
    }
    .font(Theme.mono)
    .fixedSize(horizontal: false, vertical: true)
  }
}

private enum Mark { case added, removed }

private struct SplitHalf: View {
  @Environment(\.diffColors) private var colors
  let line: DiffLine?
  let number: Int?
  let mark: Mark?

  var body: some View {
    HStack(alignment: .top, spacing: 0) {
      Text(number.map(String.init) ?? "").foregroundStyle(Theme.faint).frame(width: 40, alignment: .trailing).padding(.trailing, 8)
        .frame(maxHeight: .infinity, alignment: .top).background(numberBackground, ignoresSafeAreaEdges: [])
      Text(verbatim: shown).foregroundStyle(line?.kind == .note ? Theme.muted : Theme.text).italic(line?.kind == .note)
        .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
    }
    .padding(.vertical, 1)
    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
    .background(background, ignoresSafeAreaEdges: [])
  }

  private var shown: String {
    guard let line else { return "" }
    return line.text.isEmpty ? " " : line.text.replacingOccurrences(of: "\t", with: "    ")
  }

  private var background: Color {
    switch mark {
    case .added: colors.addedLine
    case .removed: colors.removedLine
    case nil: line == nil ? Theme.chipSoft : .clear
    }
  }

  private var numberBackground: Color {
    switch mark {
    case .added: colors.addedNumber
    case .removed: colors.removedNumber
    case nil: .clear
    }
  }
}
