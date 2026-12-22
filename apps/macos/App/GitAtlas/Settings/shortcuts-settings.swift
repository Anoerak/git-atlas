import SwiftUI

// What the menus offer, in one place. Read only.
struct ShortcutsPane: View {
  private static let groups: [(String, [(String, String)])] = [
    ("Go", [("Pull requests: Needs you", "⌘1"), ("Inbox: Unread", "⌘2"), ("Graph", "⌘3"), ("Changes", "⌘4"), ("Compare", "⌘5"),
            ("Refresh pull requests and inbox", "⌘R")]),
    ("Git", [("Fetch", "⌥⌘F"), ("Pull", "⌥⌘L"), ("Push", "⌥⌘P"), ("Open a repository", "⌘O")]),
    ("Lists and file trees", [("Move", "↑ ↓"), ("Open", "Return"), ("Fold or unfold a folder", "← →"), ("Close the panel", "Esc")]),
    ("Graph", [("Pin or unpin the selected commit", "P"), ("Select a commit for compare", "⌥ click"), ("Clear the branch focus", "Esc")]),
  ]

  var body: some View {
    Form {
      ForEach(Self.groups, id: \.0) { name, rows in
        Section(name) {
          ForEach(rows, id: \.0) { row in
            LabeledContent(row.0) { Text(row.1).monospaced().foregroundStyle(.secondary) }
          }
        }
      }
    }
    .formStyle(.grouped)
  }
}
