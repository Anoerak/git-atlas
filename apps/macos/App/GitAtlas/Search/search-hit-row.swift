import GitAtlasKit
import SwiftUI

// One match: the subject with the searched text marked, the line of the message or the changed line that matched, who and when.
struct SearchHitRow: View {
  let hit: SearchHit
  let query: SearchQuery
  let selected: Bool

  var body: some View {
    HStack(alignment: .top, spacing: 10) {
      CommitAvatar(name: hit.authorName, key: hit.avatar, size: 20).padding(.top, 1)
      VStack(alignment: .leading, spacing: 3) {
        Text(marked(hit.subject, query)).font(Theme.base).lineLimit(1)
        if let snippet = hit.snippet {
          Text(marked(snippet, query)).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1)
        }
        ForEach(hit.matches, id: \.path) { match in
          HStack(spacing: 6) {
            Text(match.path).font(Theme.mono).foregroundStyle(Theme.dim)
            if let line = match.line { Text(marked(line, query)).font(Theme.mono).foregroundStyle(Theme.secondary) }
          }
          .lineLimit(1)
        }
      }
      Spacer(minLength: 8)
      Text(hit.authorName).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1)
      Text(shortHash(hit.hash)).font(Theme.mono).foregroundStyle(Theme.muted)
      Text(Format.age(hit.authorTime)).font(Theme.small).foregroundStyle(Theme.muted).frame(width: 78, alignment: .trailing)
    }
    .padding(.horizontal, 12).padding(.vertical, 6)
    .frame(maxWidth: .infinity, alignment: .leading)
    .background(selected ? Theme.rowSelected : .clear, ignoresSafeAreaEdges: [])
    .contentShape(Rectangle())
    .accessibilityElement(children: .combine)
  }

  // The searched text on a tinted background, as in the extension.
  private func marked(_ text: String, _ query: SearchQuery) -> AttributedString {
    var out = AttributedString(text)
    for range in matchRanges(in: text, query: query) {
      if let target = Range(range, in: out) { out[target].backgroundColor = Theme.accent.opacity(0.35) }
    }
    return out
  }
}
