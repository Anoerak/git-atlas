import AppKit
import SwiftUI

// What the menus offer, in one place. Read only.
struct ShortcutsPane: View {
  private static let groups: [(String, [(String, String)])] = [
    (String(localized: "Go"), [
      (String(localized: "Pull requests: Needs you"), "⌘1"),
      (String(localized: "Inbox: Unread"), "⌘2"),
      (String(localized: "Graph"), "⌘3"),
      (String(localized: "Changes"), "⌘4"),
      (String(localized: "Compare"), "⌘5"),
      (String(localized: "Search the history, or filter the list"), "⌘F"),
      (String(localized: "Next or previous repository"), "⇧⌘] ⇧⌘["),
      (String(localized: "Refresh pull requests and inbox"), "⌘R"),
    ]),
    (String(localized: "Panels"), [
      (String(localized: "Sidebar"), "⌃⌘S"),
      (String(localized: "Details"), "⌥⌘I"),
      (String(localized: "Diff"), "⌘J"),
      (String(localized: "Commit message box"), "⇧⌘C"),
    ]),
    ("Git", [
      (String(localized: "Fetch"), "⌥⌘F"),
      (String(localized: "Pull"), "⌥⌘L"),
      (String(localized: "Push"), "⌥⌘P"),
      (String(localized: "Write the commit message with the assistant"), "⇧⌘M"),
      (String(localized: "Lost and Found"), "⇧⌘D"),
      (String(localized: "New Window"), "⌘N"),
      (String(localized: "Open a repository"), "⌘O"),
      (String(localized: "Scan a folder for repositories"), "⇧⌘O"),
    ]),
    (String(localized: "Inbox"), [
      (String(localized: "Mark the selected thread done"), "D"),
      (String(localized: "Mute the selected thread"), "M"),
    ]),
    (String(localized: "Open notch"), [
      (String(localized: "Pick a tab"), String(localized: "1 to 4, H L")),
      (String(localized: "Next repository"), "R"),
      (String(localized: "Commit message box"), "C"),
      (String(localized: "Highlight a change"), "↑ ↓"),
      (String(localized: "Stage or unstage it"), String(localized: "Space")),
      (String(localized: "Stage all, unstage all"), "A ⇧A"),
      (String(localized: "Done, mute in the inbox"), "D M"),
      (String(localized: "Close"), "Esc"),
    ]),
    (String(localized: "Lists and file trees"), [
      (String(localized: "Move"), "↑ ↓"),
      (String(localized: "Open"), String(localized: "Return")),
      (String(localized: "Fold or unfold a folder"), "← →"),
      (String(localized: "Close the panel"), "Esc"),
    ]),
    (String(localized: "Graph"), [
      (String(localized: "Pin or unpin the selected commit"), "P"),
      (String(localized: "Select a commit for compare"), String(localized: "⌥ click")),
      (String(localized: "Clear the branch focus"), "Esc"),
    ]),
  ]

  // The rows whose keys the system moves for the keyboard layout (⌘1 is ⌘& on a French one), by their menu titles.
  private static let inMenu: [String: [String]] = [
    String(localized: "Pull requests: Needs you"): [String(localized: "Pull Requests: Needs You")], String(localized: "Inbox: Unread"): [String(localized: "Inbox: Unread")],
    String(localized: "Graph"): [String(localized: "Graph")], String(localized: "Changes"): [String(localized: "Changes")], String(localized: "Compare"): [String(localized: "Compare")],
    String(localized: "Next or previous repository"): [String(localized: "Next Repository"), String(localized: "Previous Repository")],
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
