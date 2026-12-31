import GitAtlasKit
import SwiftUI

// What is searched and how: the kind of search, case and regular expression switches, the author, path and date filters.
struct SearchFilterBar: View {
  let repo: RepoModel

  var body: some View {
    VStack(alignment: .leading, spacing: 6) {
      HStack(spacing: 8) {
        Picker("Search in", selection: option(\.mode)) {
          ForEach(SearchMode.allCases, id: \.self) { Text($0.label).tag($0) }
        }
        .pickerStyle(.segmented).labelsHidden().frame(maxWidth: 340)
        Toggle(isOn: option(\.matchCase)) { Text("Aa").font(.system(size: 12, weight: .semibold)) }
          .toggleStyle(.button).help("Match case").accessibilityLabel("Match case")
        Toggle(isOn: option(\.regex)) { Text(".*").font(.system(size: 12, weight: .semibold, design: .monospaced)) }
          .toggleStyle(.button).help("Regular expression").accessibilityLabel("Regular expression")
        Spacer(minLength: 0)
        if repo.searchState.running { ProgressView().controlSize(.small) }
      }
      HStack(spacing: 8) {
        filter(String(localized: "Author"), value: repo.searchState.author, icon: "person") { await repo.chooseAuthor() } clear: { repo.searchState.author = nil; repo.searchNow() }
        filter(String(localized: "Any path"), value: repo.searchState.path, icon: "folder") { await repo.choosePath() } clear: { repo.searchState.path = nil; repo.searchNow() }
        Picker("Date", selection: option(\.range)) {
          ForEach(DateRange.allCases, id: \.self) { Text($0.label).tag($0) }
        }
        .labelsHidden().fixedSize().help("Only commits from this period")
        Spacer(minLength: 0)
      }
      Text(describeSearch(repo.searchState.result, loaded: repo.graph?.rows.filter { $0.hash != wipHash }.count ?? 0, loading: repo.searchState.running))
        .font(Theme.small).foregroundStyle(Theme.secondary)
    }
    .padding(.horizontal, 12).padding(.vertical, 8)
    .background(Theme.bar)
  }

  // A change to an option searches again at once.
  private func option<Value>(_ path: WritableKeyPath<SearchState, Value>) -> Binding<Value> {
    Binding(get: { repo.searchState[keyPath: path] }, set: { value in
      repo.searchState[keyPath: path] = value
      repo.searchNow()
    })
  }

  private func shortened(_ text: String) -> String { text.count > 28 ? String(text.prefix(27)) + "…" : text }

  // A chip that asks for the value when pressed, with its own button to take the filter off.
  private func filter(_ title: String, value: String?, icon: String, ask: @escaping () async -> Void, clear: @escaping () -> Void) -> some View {
    HStack(spacing: 2) {
      Button { Task { await ask() } } label: {
        Label(shortened(value ?? title), systemImage: icon).labelStyle(.titleAndIcon).lineLimit(1)
      }
      .fixedSize()
      .help(value == nil ? "Only commits matching a \(title.lowercased())" : "Change the filter")
      if value != nil {
        Button(action: clear) { Image(systemName: "xmark.circle.fill").foregroundStyle(Theme.muted) }.accessibilityLabel("Clear the search")
          .buttonStyle(.borderless).help("Remove the filter").accessibilityLabel("Remove the \(title.lowercased()) filter")
      }
    }
  }
}
