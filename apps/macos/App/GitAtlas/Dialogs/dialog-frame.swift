import SwiftUI

// A sheet: title and a line under it, the content, and a foot with a note on the left and the buttons on the right.
struct DialogFrame<Content: View, Buttons: View>: View {
  let title: String
  var subtitle = ""
  var note = ""
  var noteIsError = false
  @ViewBuilder let content: Content
  @ViewBuilder let buttons: Buttons

  var body: some View {
    VStack(spacing: 0) {
      VStack(alignment: .leading, spacing: 3) {
        Text(title).font(.system(size: 15, weight: .semibold))
        if !subtitle.isEmpty { Text(subtitle).font(Theme.small).foregroundStyle(Theme.secondary).fixedSize(horizontal: false, vertical: true) }
      }
      .frame(maxWidth: .infinity, alignment: .leading)
      .padding(.horizontal, 20).padding(.top, 18).padding(.bottom, 12)
      content
      Divider()
      HStack(spacing: 10) {
        Text(note).font(Theme.small).foregroundStyle(noteIsError ? Theme.failing : Theme.secondary).fixedSize(horizontal: false, vertical: true)
        Spacer(minLength: 12)
        buttons.layoutPriority(1)
      }
      .padding(.horizontal, 20).padding(.vertical, 12)
    }
    .lookBackground()
  }
}
