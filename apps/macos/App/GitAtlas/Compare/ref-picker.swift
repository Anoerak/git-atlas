import GitAtlasKit
import SwiftUI

// A chip that says which ref one side of the comparison is, and a menu to change it.
struct RefPicker: View {
  let title: String
  let value: String?
  let refs: RefsData?
  let choose: (String) -> Void

  var body: some View {
    Menu {
      if let refs {
        Section("Branches") { ForEach(refs.branches, id: \.fullName) { item($0.name) } }
        if !refs.remotes.isEmpty { Section("Remote branches") { ForEach(refs.remotes, id: \.fullName) { item($0.name) } } }
        if !refs.tags.isEmpty { Section("Tags") { ForEach(refs.tags, id: \.fullName) { item($0.name) } } }
      }
    } label: {
      HStack(spacing: 6) {
        Text(title).font(Theme.small).foregroundStyle(Theme.muted)
        Text(value ?? String(localized: "Choose…")).font(Theme.base.weight(.medium)).foregroundStyle(value == nil ? Theme.muted : Theme.strong).lineLimit(1)
      }
    }
    .menuStyle(.button)
    .fixedSize()
    .help("Choose the \(title.lowercased()) ref")
  }

  private func item(_ name: String) -> some View {
    Button { choose(name) } label: { Text(name) }
  }
}
