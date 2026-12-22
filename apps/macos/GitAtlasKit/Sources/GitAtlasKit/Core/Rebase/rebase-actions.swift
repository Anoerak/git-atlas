import Foundation

public struct ActionInfo: Sendable {
  public var action: RebaseAction
  public var label: String
  public var hint: String
  public var key: String
}

// In the order the picker lists them; Drop sits apart at the end.
public let actionList: [ActionInfo] = [
  ActionInfo(action: .pick, label: "Pick", hint: "Keep the commit as it is", key: "P"),
  ActionInfo(action: .reword, label: "Reword", hint: "Keep the changes, write a new message", key: "R"),
  ActionInfo(action: .edit, label: "Edit", hint: "Stop here so you can amend the commit", key: "E"),
  ActionInfo(action: .squash, label: "Squash", hint: "Meld into the commit below and combine both messages", key: "S"),
  ActionInfo(action: .fixup, label: "Fixup", hint: "Meld into the commit below and keep its message", key: "F"),
  ActionInfo(action: .drop, label: "Drop", hint: "Remove the commit and its changes", key: "D"),
]

public func actionInfo(_ action: RebaseAction) -> ActionInfo { actionList.first { $0.action == action }! }

public func actionForKey(_ key: String) -> RebaseAction? { actionList.first { $0.key == key.uppercased() }?.action }
