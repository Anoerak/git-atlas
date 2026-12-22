import AppKit

// What the context menus of the notch put on the pasteboard.
func copyText(_ text: String) {
  NSPasteboard.general.clearContents()
  NSPasteboard.general.setString(text, forType: .string)
}
