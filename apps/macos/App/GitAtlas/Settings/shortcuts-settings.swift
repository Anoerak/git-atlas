import SwiftUI

// What the menus offer, in one place. Read only.
struct ShortcutsPane: View {
  private static let groups: [(String, [(String, String)])] = [
    ("Go", [("Pull requests: Needs you", "⌘1"), ("Inbox: Unread", "⌘2"), ("Graph", "⌘3"), ("Changes", "⌘4"), ("Compare", "⌘5"),
            ("Search the history, or filter the list", "⌘F"), ("Next or previous repository", "⇧⌘] ⇧⌘["), ("Refresh pull requests and inbox", "⌘R")]),
    ("Panels", [("Sidebar", "⌃⌘S"), ("Details", "⌥⌘I"), ("Diff", "⌘J"), ("Commit message box", "⇧⌘C")]),
    ("Git", [("Fetch", "⌥⌘F"), ("Pull", "⌥⌘L"), ("Push", "⌥⌘P"), ("Write the commit message with Copilot", "⇧⌘M"), ("Lost and Found", "⇧⌘D"),
             ("Open a repository", "⌘O"), ("Scan a folder for repositories", "⇧⌘O")]),
    ("Inbox", [("Mark the selected thread done", "D"), ("Mute the selected thread", "M")]),
    ("Open notch", [("Pick a tab", "1 to 4, H L"), ("Next repository", "R"), ("Commit message box", "C"), ("Highlight a change", "↑ ↓"),
                    ("Stage or unstage it", "Space"), ("Stage all, unstage all", "A ⇧A"), ("Done, mute in the inbox", "D M"), ("Close", "Esc")]),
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
