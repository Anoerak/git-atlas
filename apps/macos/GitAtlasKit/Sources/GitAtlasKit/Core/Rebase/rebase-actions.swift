import Foundation

public struct ActionInfo: Sendable {
  public var action: RebaseAction
  public var label: String
  public var hint: String
  public var key: String
}

// In the order the picker lists them; Drop sits apart at the end.
public let actionList: [ActionInfo] = [
  ActionInfo(action: .pick, label: String(localized: "Pick", bundle: .module), hint: String(localized: "Keep the commit as it is", bundle: .module), key: "P"),
  ActionInfo(action: .reword, label: String(localized: "Reword", bundle: .module), hint: String(localized: "Keep the changes, write a new message", bundle: .module), key: "R"),
  ActionInfo(action: .edit, label: String(localized: "Edit", bundle: .module), hint: String(localized: "Stop here so you can amend the commit", bundle: .module), key: "E"),
  ActionInfo(action: .squash, label: String(localized: "Squash", bundle: .module), hint: String(localized: "Meld into the commit below and combine both messages", bundle: .module), key: "S"),
  ActionInfo(action: .fixup, label: String(localized: "Fixup", bundle: .module), hint: String(localized: "Meld into the commit below and keep its message", bundle: .module), key: "F"),
  ActionInfo(action: .drop, label: String(localized: "Drop", bundle: .module), hint: String(localized: "Remove the commit and its changes", bundle: .module), key: "D"),
]

public func actionInfo(_ action: RebaseAction) -> ActionInfo { actionList.first { $0.action == action }! }

public func actionForKey(_ key: String) -> RebaseAction? { actionList.first { $0.key == key.uppercased() }?.action }
