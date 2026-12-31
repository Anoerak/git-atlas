import GitAtlasKit
import SwiftUI

// What the graph area shows while the search box is open: the options, and the matches in the whole history.
struct SearchView: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel

  private var state: SearchState { repo.searchState }
  private var loaded: Int { repo.graph?.rows.filter { $0.hash != wipHash }.count ?? 0 }

  var body: some View {
    VStack(spacing: 0) {
      SearchFilterBar(repo: repo)
      Divider()
      content
      if let foot = footText { Text(foot).font(Theme.small).foregroundStyle(Theme.secondary).frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 12).padding(.vertical, 6).background(Theme.bar) }
    }
  }

  private var footText: String? {
    let text = describeSearchFoot(state.result)
    return text.isEmpty ? nil : text
  }

  @ViewBuilder private var content: some View {
    if repo.search.trimmingCharacters(in: .whitespaces).isEmpty {
      message(String(localized: "Search the whole history"), state.mode.note)
    } else if let result = state.result, let query = state.ran {
      if let error = result.error {
        message(String(localized: "This search cannot run"), error)
      } else if result.hits.isEmpty {
        message(String(localized: "No commits match"), describeSearch(result, loaded: loaded, loading: false))
      } else {
        results(result, query)
      }
    } else {
      message(String(localized: "Searching..."), String(localized: "Looking through the whole history."))
    }
  }

  private func results(_ result: SearchResult, _ query: SearchQuery) -> some View {
    ScrollView {
      LazyVStack(spacing: 0) {
        ForEach(result.hits) { hit in
          SearchHitRow(hit: hit, query: query, selected: hit.hash == repo.selectedHash)
            .onTapGesture(count: 2) { show(hit) }
            .onTapGesture { Task { await repo.select(hit.hash) } }
            .contextMenu {
              Button("Show in graph") { show(hit) }
              Button("Copy hash") { copy(hit.hash) }
            }
        }
      }
    }
    .focusable().focusEffectDisabled()
    .onKeyPress(.downArrow) { move(1, result) }
    .onKeyPress(.upArrow) { move(-1, result) }
    .onKeyPress(.return) {
      if let hash = repo.selectedHash { Task { await repo.reveal(hash) } }
      return .handled
    }
  }

  private func message(_ title: String, _ text: String) -> some View {
    VStack(spacing: 6) {
      Text(title).font(.system(size: 14, weight: .semibold))
      Text(text).font(Theme.base).foregroundStyle(Theme.secondary).multilineTextAlignment(.center)
    }
    .padding(24).frame(maxWidth: .infinity, maxHeight: .infinity)
  }

  private func show(_ hit: SearchHit) { Task { await repo.reveal(hit.hash) } }

  private func copy(_ text: String) {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
  }

  // The arrow keys walk the results from the list; the details follow.
  private func move(_ step: Int, _ result: SearchResult) -> KeyPress.Result {
    guard !result.hits.isEmpty else { return .handled }
    let from = result.hits.firstIndex { $0.hash == repo.selectedHash }
    let next = from.map { min(max($0 + step, 0), result.hits.count - 1) } ?? (step > 0 ? 0 : result.hits.count - 1)
    Task { await repo.select(result.hits[next].hash) }
    return .handled
  }
}
