import GitAtlasKit
import SwiftUI

// How the lines of a hunk are laid out: removed above added, or the two sides in columns. Remembered.
enum DiffMode: String, CaseIterable {
  case inline = "Inline"
  case sideBySide = "Side by side"

  var title: String { self == .inline ? String(localized: "Top and bottom") : String(localized: "Side by side") }
  var symbol: String { self == .inline ? "rectangle.split.1x2" : "rectangle.split.2x1" }
  var explanation: String { self == .inline ? String(localized: "Removed lines above the added ones") : String(localized: "The old and the new in two columns") }
}

// The two layouts as icons, for a diff's header. It changes the one view; the layout a diff opens in is a setting.
struct LayoutPicker: View {
  @Binding var mode: DiffMode

  var body: some View {
    Picker("Layout", selection: $mode) {
      ForEach(DiffMode.allCases, id: \.rawValue) { Label($0.title, systemImage: $0.symbol).tag($0) }
    }
    .pickerStyle(.segmented).labelStyle(.iconOnly).labelsHidden().frame(width: 70).help("\(mode.title): \(mode.explanation). Click to switch this view.")
  }
}

// Hunk headers and lines in one list, so the lazy stack has a single sequence of rows to lay out.
struct DiffRowItem: Identifiable {
  let id: Int
  var hunk: DiffHunk?
  var line: DiffLine?
  var split: SplitRow?
}

func rows(_ diff: FileDiff, mode: DiffMode) -> [DiffRowItem] {
  var items: [DiffRowItem] = []
  for hunk in diff.hunks {
    items.append(DiffRowItem(id: items.count, hunk: hunk))
    switch mode {
    case .inline: for line in hunk.lines { items.append(DiffRowItem(id: items.count, line: line)) }
    case .sideBySide: for pair in splitRows(hunk) { items.append(DiffRowItem(id: items.count, split: pair)) }
    }
  }
  return items
}

struct HunkHeaderRow: View {
  let hunk: DiffHunk

  var body: some View {
    HStack(spacing: 10) {
      Text(hunk.header).font(Theme.mono).foregroundStyle(Theme.moved)
      if !hunk.section.isEmpty { Text(hunk.section).font(Theme.mono).foregroundStyle(Theme.dim).lineLimit(1) }
      Spacer(minLength: 0)
    }
    .padding(.horizontal, 12).frame(height: 24)
    .background(Theme.moved.opacity(0.12), ignoresSafeAreaEdges: [])
  }
}

struct DiffLineRow: View {
  @Environment(\.diffColors) private var colors
  let line: DiffLine

  var body: some View {
    HStack(alignment: .top, spacing: 0) {
      gutter(line.oldNumber)
      gutter(line.newNumber)
      Text(sign).frame(width: 18).foregroundStyle(tint ?? Theme.faint)
      Text(verbatim: shown).foregroundStyle(line.kind == .note ? Theme.muted : Theme.text).italic(line.kind == .note)
        .frame(maxWidth: .infinity, alignment: .leading).textSelection(.enabled)
    }
    .font(Theme.mono)
    .padding(.vertical, 1)
    .background(lineBackground, ignoresSafeAreaEdges: [])
    .fixedSize(horizontal: false, vertical: true)
  }

  // The number columns run the height of the line, also when a long line wraps.
  private func gutter(_ number: Int?) -> some View {
    Text(number.map(String.init) ?? "").foregroundStyle(Theme.faint).frame(width: 46, alignment: .trailing).padding(.trailing, 6)
      .frame(maxHeight: .infinity, alignment: .top).background(numberBackground, ignoresSafeAreaEdges: [])
  }

  private var lineBackground: Color {
    switch line.kind {
    case .added: colors.addedLine
    case .removed: colors.removedLine
    case .conflict: Theme.running.opacity(0.22)
    case .context, .note: .clear
    }
  }

  private var numberBackground: Color {
    switch line.kind {
    case .added: colors.addedNumber
    case .removed: colors.removedNumber
    case .conflict: Theme.running.opacity(0.3)
    case .context, .note: .clear
    }
  }

  private var shown: String { line.text.isEmpty ? " " : line.text.replacingOccurrences(of: "\t", with: "    ") }

  private var sign: String {
    switch line.kind {
    case .added: "+"
    case .removed: "−"
    case .note: "\\"
    case .conflict: "!"
    case .context: ""
    }
  }

  private var tint: Color? {
    switch line.kind {
    case .added: colors.added
    case .removed: colors.removed
    case .conflict: Theme.running
    case .context, .note: nil
    }
  }
}
