import AppKit
import SwiftUI

// SwiftUI's Table never scrolls to a row that is selected from code (a click on the status line, say), and a row that is not on screen yet is
// not selected in the table view either. So this scrolls the table view behind it to the row's position, worked out from the order shown.
// It only acts when `key` changes, so a refresh never moves a list the person has scrolled. The table is the one with several columns;
// the sidebar list has one.
struct TableReveal: NSViewRepresentable {
  let row: Int?
  let key: String

  final class Coordinator { var last = "" }

  func makeCoordinator() -> Coordinator { Coordinator() }

  func makeNSView(context: Context) -> NSView { NSView(frame: .zero) }

  func updateNSView(_ view: NSView, context: Context) {
    guard let row, context.coordinator.last != key else { return }
    context.coordinator.last = key
    // A group that opens in the same update adds its rows a moment later, so the scroll is tried twice.
    for delay in [0.0, 0.15] {
      DispatchQueue.main.asyncAfter(deadline: .now() + delay) { [weak view] in
        guard let table = view?.window?.contentView?.multiColumnTable(), row < table.numberOfRows else { return }
        table.scrollRowToVisible(row)
      }
    }
  }
}

private extension NSView {
  func multiColumnTable() -> NSTableView? {
    if let table = self as? NSTableView, table.tableColumns.count > 1 { return table }
    for subview in subviews { if let found = subview.multiColumnTable() { return found } }
    return nil
  }
}
