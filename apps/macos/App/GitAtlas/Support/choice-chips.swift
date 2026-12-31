import SwiftUI

struct Chip {
  var name: String
  var help = ""
}

// Names as buttons that stay down when chosen: labels, people.
struct ChoiceChips: View {
  let chips: [Chip]
  @Binding var chosen: Set<String>

  var body: some View {
    FlowLayout(spacing: 4) {
      ForEach(chips, id: \.name) { chip in
        Toggle(isOn: Binding(get: { chosen.contains(chip.name) }, set: { if $0 { chosen.insert(chip.name) } else { chosen.remove(chip.name) } })) {
          // The mark, not only the colour, which a window in the background does not show.
          HStack(spacing: 3) {
            if chosen.contains(chip.name) { Image(systemName: "checkmark") }
            Text(chip.name)
          }
        }
        .toggleStyle(.button).controlSize(.small).help(chip.help)
      }
    }
  }
}
