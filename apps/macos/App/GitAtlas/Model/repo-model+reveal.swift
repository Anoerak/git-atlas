import GitAtlasKit

extension RepoModel {
  // Selects a commit and asks the graph to scroll to it, loading further pages when it is older than what is shown (up to five pages).
  func reveal(_ hash: String) async {
    endSearch()
    for _ in 0..<5 {
      if graph?.rows.contains(where: { $0.hash == hash }) == true || graph?.hasMore != true { break }
      await showMore()
    }
    guard graph?.rows.contains(where: { $0.hash == hash }) == true else {
      say(String(localized: "That commit is not in the graph: it may be hidden by the branch filter or older than the commits loaded."))
      return
    }
    await select(hash)
    revealHash = hash
  }
}
