import GitAtlasKit
import SwiftUI

// The repository's labels as buttons that stay down when chosen.
struct LabelChips: View {
  let labels: [RepoChoices.Label]
  @Binding var chosen: Set<String>

  var body: some View {
    FlowLayout(spacing: 4) {
      ForEach(labels, id: \.name) { label in
        Toggle(isOn: Binding(get: { chosen.contains(label.name) }, set: { if $0 { chosen.insert(label.name) } else { chosen.remove(label.name) } })) {
          // The mark, not only the colour, which a window in the background does not show.
          HStack(spacing: 3) {
            if chosen.contains(label.name) { Image(systemName: "checkmark") }
            Text(label.name)
          }
        }
        .toggleStyle(.button).controlSize(.small).help(label.description)
      }
    }
  }
}
