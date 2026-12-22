import SwiftUI

// One place for the message editor, so the placeholder sits exactly where the first typed character will:
// TextEditor insets its text by the line fragment padding (5 pt) and nothing vertically.
struct CommitMessageField: View {
  @Binding var text: String
  var size: CGFloat
  var placeholder: Color = .secondary

  var body: some View {
    ZStack(alignment: .topLeading) {
      TextEditor(text: $text).scrollContentBackground(.hidden).scrollIndicators(.never).font(.system(size: size))
      if text.isEmpty {
        Text("Message (⌘↵ to commit)").font(.system(size: size)).foregroundStyle(placeholder).padding(.leading, 5).allowsHitTesting(false)
      }
    }
  }
}
