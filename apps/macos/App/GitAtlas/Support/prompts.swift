import AppKit
import GitAtlasKit

// The questions an action asks before it runs: a confirmation, a name, a choice. Modal alerts, so the window and the notch ask the same way.
@MainActor
enum Prompts {
  // A debug build can answer for itself, so an action can be run from a launch option and checked without a click.
  private static var automatic: Bool {
    #if DEBUG
    ProcessInfo.processInfo.environment["GITATLAS_AUTOCONFIRM"] != nil
    #else
    false
    #endif
  }

  private static var answer: String? {
    #if DEBUG
    ProcessInfo.processInfo.environment["GITATLAS_ANSWER"]
    #else
    nil
    #endif
  }

  private static let dangerous: Set<String> = ["Delete", "Delete anyway", "Discard", "Hard reset", "Drop", "Force push"]

  static func confirm(_ confirmation: Confirmation) -> Bool {
    if automatic { return true }
    let alert = NSAlert()
    alert.messageText = confirmation.question
    if let detail = confirmation.detail { alert.informativeText = detail }
    if dangerous.contains(confirmation.action) { alert.alertStyle = .warning }
    alert.addButton(withTitle: confirmation.action)
    alert.addButton(withTitle: "Cancel")
    NSApp.activate()
    return alert.runModal() == .alertFirstButtonReturn
  }

  // Asks until the text passes `validate` (which returns what is wrong, or nil) or the person cancels.
  static func askText(_ prompt: String, value: String = "", placeholder: String = "", action: String = "OK", validate: (String) async -> String? = { _ in nil }) async -> String? {
    if automatic { return answer ?? value }
    var text = value
    var problem: String?
    while true {
      let alert = NSAlert()
      alert.messageText = prompt
      if let problem { alert.informativeText = problem }
      let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 300, height: 24))
      field.stringValue = text
      field.placeholderString = placeholder
      alert.accessoryView = field
      alert.addButton(withTitle: action)
      alert.addButton(withTitle: "Cancel")
      alert.window.initialFirstResponder = field
      NSApp.activate()
      guard alert.runModal() == .alertFirstButtonReturn else { return nil }
      text = field.stringValue
      problem = await validate(text)
      if problem == nil { return text }
    }
  }

  // A question with several buttons and a Cancel last; the index of the button, or nil when cancelled.
  static func tell(_ message: String) {
    if automatic { return }
    let alert = NSAlert()
    alert.messageText = message
    NSApp.activate()
    alert.runModal()
  }

  static func ask(_ question: String, detail: String, buttons: [String]) -> Int? {
    if automatic { return Int(answer ?? "") ?? 0 }
    let alert = NSAlert()
    alert.messageText = question
    alert.informativeText = detail
    for title in buttons + ["Cancel"] { alert.addButton(withTitle: title) }
    NSApp.activate()
    let index = alert.runModal().rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
    return index < buttons.count ? index : nil
  }

  // One of a few named options; the index of the choice, or nil when cancelled.
  static func choose(_ prompt: String, options: [String], action: String = "OK") -> Int? {
    if automatic { return Int(answer ?? "") ?? 0 }
    let alert = NSAlert()
    alert.messageText = prompt
    let popup = NSPopUpButton(frame: NSRect(x: 0, y: 0, width: 300, height: 26), pullsDown: false)
    popup.addItems(withTitles: options)
    alert.accessoryView = popup
    alert.addButton(withTitle: action)
    alert.addButton(withTitle: "Cancel")
    NSApp.activate()
    return alert.runModal() == .alertFirstButtonReturn ? popup.indexOfSelectedItem : nil
  }
}
