import SwiftUI

// The title of a group row: the name in small capitals and how many rows it holds.
struct GroupTitle: View {
  let title: String
  let count: Int

  var body: some View {
    HStack(spacing: 6) {
      Text(title).font(.system(size: 11, weight: .semibold)).tracking(0.55)
      Text("\(count)").font(.system(size: 11, weight: .semibold)).padding(.horizontal, 6).background(Theme.chip, in: Capsule())
    }
    .rowInk(Theme.dim)
    .fixedSize()
  }
}

// The reason of a notification, in a small rounded label. It starts at the column's left edge, where the header's text starts.
struct ReasonPill: View {
  let text: String

  var body: some View {
    Text(text).font(Theme.small).foregroundStyle(Theme.dim).lineLimit(1)
      .padding(.horizontal, 7).padding(.vertical, 2)
      .background(Theme.chipSoft, in: RoundedRectangle(cornerRadius: 5))
  }
}
