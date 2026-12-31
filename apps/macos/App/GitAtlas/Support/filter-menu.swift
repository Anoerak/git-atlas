import SwiftUI

// A glass menu that filters on any of its ticked values; with none ticked it filters on nothing.
struct FilterMenu: View {
  let title: String
  let values: [String]
  @Binding var selection: [String]
  var allWord = String(localized: "filter.all", defaultValue: "All")
  let name: (String) -> String

  var body: some View {
    Menu {
      ForEach(values, id: \.self) { value in
        Toggle(name(value), isOn: Binding(get: { selection.contains(value) }, set: { on in
          if on { selection.append(value) } else { selection.removeAll { $0 == value } }
        }))
      }
      if !selection.isEmpty { Divider(); Button("Show all") { selection = [] } }
    } label: {
      HStack(spacing: 4) {
        Text(title).foregroundStyle(Theme.dim)
        Text(selection.isEmpty ? allWord : (selection.count == 1 ? name(selection[0]) : "\(selection.count)")).fontWeight(.semibold)
      }
    }
    .menuStyle(.button).buttonStyle(.glass)
  }
}
