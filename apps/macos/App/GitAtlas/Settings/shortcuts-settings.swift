import AppKit
import SwiftUI

// What the menus offer, in one place. Read only.
struct ShortcutsPane: View {
  private static let groups: [(String, [(String, String)])] = [
    ("Go", [("Pull requests: Needs you", "⌘1"), ("Inbox: Unread", "⌘2"), ("Graph", "⌘3"), ("Changes", "⌘4"), ("Compare", "⌘5"),
            ("Search the history, or filter the list", "⌘F"), ("Next or previous repository", "⇧⌘] ⇧⌘["), ("Refresh pull requests and inbox", "⌘R")]),
    ("Panels", [("Sidebar", "⌃⌘S"), ("Details", "⌥⌘I"), ("Diff", "⌘J"), ("Commit message box", "⇧⌘C")]),
    ("Git", [("Fetch", "⌥⌘F"), ("Pull", "⌥⌘L"), ("Push", "⌥⌘P"), ("Write the commit message with the assistant", "⇧⌘M"), ("Lost and Found", "⇧⌘D"),
             ("Open a repository", "⌘O"), ("Scan a folder for repositories", "⇧⌘O")]),
    ("Inbox", [("Mark the selected thread done", "D"), ("Mute the selected thread", "M")]),
    ("Open notch", [("Pick a tab", "1 to 4, H L"), ("Next repository", "R"), ("Commit message box", "C"), ("Highlight a change", "↑ ↓"),
                    ("Stage or unstage it", "Space"), ("Stage all, unstage all", "A ⇧A"), ("Done, mute in the inbox", "D M"), ("Close", "Esc")]),
    ("Lists and file trees", [("Move", "↑ ↓"), ("Open", "Return"), ("Fold or unfold a folder", "← →"), ("Close the panel", "Esc")]),
    ("Graph", [("Pin or unpin the selected commit", "P"), ("Select a commit for compare", "⌥ click"), ("Clear the branch focus", "Esc")]),
  ]

  // The rows whose keys the system moves for the keyboard layout (⌘1 is ⌘& on a French one), by their menu titles.
  private static let inMenu: [String: [String]] = [
    "Pull requests: Needs you": ["Pull Requests: Needs You"], "Inbox: Unread": ["Inbox: Unread"], "Graph": ["Graph"], "Changes": ["Changes"],
    "Compare": ["Compare"], "Next or previous repository": ["Next Repository", "Previous Repository"],
  ]

  var body: some View {
    Form {
      SettingsHeader(pane: .shortcuts)
      ForEach(Self.groups, id: \.0) { name, rows in
        Section(name) {
          ForEach(rows, id: \.0) { row in
            LabeledContent(row.0) {
              Text(Self.keys(row.0, row.1)).monospaced().foregroundStyle(.secondary)
                .padding(.horizontal, 8).padding(.vertical, 2).background(.quaternary.opacity(0.5), in: .rect(cornerRadius: 6))
            }
          }
        }
      }
    }
    .formStyle(.grouped)
  }

  private static func keys(_ label: String, _ written: String) -> String {
    let found = (inMenu[label] ?? []).compactMap { menuKeys($0, in: NSApp.mainMenu) }
    return found.isEmpty ? written : found.joined(separator: " ")
  }

  private static func menuKeys(_ title: String, in menu: NSMenu?) -> String? {
    for item in menu?.items ?? [] {
      if item.title == title, !item.keyEquivalent.isEmpty {
        let held: [(NSEvent.ModifierFlags, String)] = [(.control, "⌃"), (.option, "⌥"), (.shift, "⇧"), (.command, "⌘")]
        return held.filter { item.keyEquivalentModifierMask.contains($0.0) }.map(\.1).joined() + item.keyEquivalent.uppercased()
      }
      if let found = menuKeys(title, in: item.submenu) { return found }
    }
    return nil
  }
}
