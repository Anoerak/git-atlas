import GitAtlasKit

// The options and answer of the whole-history search; the text itself is `RepoModel.search`.
struct SearchState: Equatable {
  var mode = SearchMode.message
  var matchCase = false
  var regex = false
  var author: String?
  var path: String?
  var range = DateRange.any
  var result: SearchResult?
  // The query `result` answers, so the marks follow what was searched and not what is being typed.
  var ran: SearchQuery?
  var running = false
}

extension RepoModel {
  var searchQuery: SearchQuery {
    SearchQuery(text: search.trimmingCharacters(in: .whitespaces), mode: searchState.mode, matchCase: searchState.matchCase, regex: searchState.regex,
                author: searchState.author, range: searchState.range, path: searchState.path, scope: filter)
  }

  // Typing waits a moment so that each key does not search the whole history.
  func searchSoon() {
    searchTask?.cancel()
    searchTask = Task {
      try? await Task.sleep(for: .milliseconds(250))
      if !Task.isCancelled { await performSearch() }
    }
  }

  func searchNow() {
    searchTask?.cancel()
    searchTask = Task { await performSearch() }
  }

  private func performSearch() async {
    searchSequence += 1
    let sequence = searchSequence
    let query = searchQuery
    guard !query.text.isEmpty else {
      searchState.result = nil
      searchState.ran = nil
      searchState.running = false
      return
    }
    searchState.running = true
    let result = await readSearch(git, query: query)
    guard sequence == searchSequence, !Task.isCancelled else { return }
    searchState.result = result
    searchState.ran = query
    searchState.running = false
  }

  // Closing keeps the chosen commit selected; the graph scrolls to it when it has it.
  func endSearch() {
    searchTask?.cancel()
    searchSequence += 1
    search = ""
    searchState.result = nil
    searchState.ran = nil
    searchState.running = false
    searchOpen = false
  }

  func chooseAuthor() async {
    guard let text = await Prompts.askText(String(localized: "Only commits by this author"), value: searchState.author ?? "", placeholder: String(localized: "Name or email"), action: String(localized: "Filter")) else { return }
    searchState.author = text.isEmpty ? nil : text
    searchNow()
  }

  func choosePath() async {
    guard let text = await Prompts.askText(String(localized: "Only commits that touch this path"), value: searchState.path ?? "", placeholder: String(localized: "Folder or file, such as src/auth"), action: String(localized: "Filter")) else { return }
    searchState.path = text.isEmpty ? nil : text
    searchNow()
  }
}
