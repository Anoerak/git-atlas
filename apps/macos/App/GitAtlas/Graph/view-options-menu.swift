import GitAtlasKit
import SwiftUI

// The graph's view options, as in the extension: what it shows, and how plain commits and dates are drawn.
struct ViewOptionsMenu: View {
  let repo: RepoModel
  let words: Bool
  @AppStorage(StoreKey.collapseRuns, store: AppDefaults.store) private var collapseRuns = false
  @AppStorage(StoreKey.runLength, store: AppDefaults.store) private var runLength = 2
  @AppStorage(StoreKey.dateHeadings, store: AppDefaults.store) private var dateHeadings = false

  var body: some View {
    Menu {
      Section("Show") {
        flag(String(localized: "Remote branches"), \.remotes)
        flag(String(localized: "Tags"), \.tags)
        flag(String(localized: "Stashes"), \.stashes)
        flag(String(localized: "First-parent only"), \.firstParent).help("Hides commits that were merged in from other branches")
      }
      Section("List") {
        Toggle("Collapse plain commits", isOn: $collapseRuns).help("Folds runs with no branch, tag or merge into one line")
        Picker("Fold runs of", selection: $runLength) {
          ForEach(2...9, id: \.self) { Text("\($0) or more").tag($0) }
        }
        .disabled(!collapseRuns)
        Toggle("Date headings", isOn: $dateHeadings).help("Today, Yesterday, Last 7 days, then by month")
      }
    } label: {
      Label("View", systemImage: "slider.horizontal.3").labelStyle(ToolbarWords(shown: words))
    }
    .accessibilityLabel("View options")
    .help("View options")
  }

  private func flag(_ title: String, _ path: WritableKeyPath<GraphFilter, Bool>) -> some View {
    Toggle(title, isOn: Binding(get: { repo.filter[keyPath: path] }, set: { on in
      var next = repo.filter
      next[keyPath: path] = on
      Task { await repo.setFilter(next) }
    }))
  }
}
