import GitAtlasKit
import SwiftUI

// "Would conflict in 2 files" or "Merges cleanly", with the files named when there are conflicts.
struct MergeBannerView: View {
  let banner: MergeBanner
  let conflicts: [String]

  var body: some View {
    HStack(alignment: .top, spacing: 10) {
      Image(systemName: banner.warns ? "exclamationmark.triangle.fill" : "checkmark.circle.fill").foregroundStyle(tone).padding(.top, 1)
      VStack(alignment: .leading, spacing: 3) {
        Text(banner.title).font(Theme.base.weight(.semibold)).foregroundStyle(Theme.strong)
        Text(banner.text).font(Theme.small).foregroundStyle(Theme.secondary)
        ForEach(conflicts, id: \.self) { Text($0).font(Theme.mono).foregroundStyle(Theme.removed) }
      }
      Spacer(minLength: 0)
    }
    .padding(10)
    .background(tone.opacity(0.12), in: RoundedRectangle(cornerRadius: 10, style: .continuous))
    .accessibilityElement(children: .combine)
  }

  private var tone: Color { banner.warns ? Theme.running : Theme.passing }
}
