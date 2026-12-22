import Foundation

public struct TodoFile: Equatable, Sendable {
  public var name: String
  public var text: String
}

public struct Todo: Equatable, Sendable {
  public var text: String
  // The messages the todo reads back, written next to it before the rebase starts.
  public var files: [TodoFile]
}

// A path inside single quotes for the shell git runs `exec` lines with.
public func shellQuote(_ path: String) -> String {
  "'" + path.replacingOccurrences(of: "\\", with: "/").replacingOccurrences(of: "'", with: "'\\''") + "'"
}

// The todo list for `git rebase -i`. Messages the user wrote are set with an amend after the commit they belong to, so no editor ever
// opens; a group with such a message melts its members with `fixup` and lets the amend decide the text.
public func buildTodo(_ steps: [PlanStep], dir: String, git: String) -> Todo {
  var lines: [String] = []
  var files: [TodoFile] = []
  var open: PlanStep?

  func close() {
    guard let message = open?.message else { return }
    let name = "message-\(files.count + 1).txt"
    files.append(TodoFile(name: name, text: message.replacingOccurrences(of: "\\s+$", with: "", options: .regularExpression) + "\n"))
    lines.append("exec \(shellQuote(git)) commit --amend --allow-empty -F \(shellQuote("\(dir)/\(name)"))")
  }

  for step in steps {
    if step.action == .drop {
      lines.append("drop \(step.hash)")
    } else if melts(step.action), let current = open {
      lines.append("\(current.message != nil ? "fixup" : step.action.rawValue) \(step.hash)")
    } else {
      close()
      open = step
      lines.append("\(step.action == .edit ? "edit" : "pick") \(step.hash)")
    }
  }
  close()
  return Todo(text: lines.joined(separator: "\n") + "\n", files: files)
}
