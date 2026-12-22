import AppKit
import GitAtlasKit

extension AppModel {
  // The gitatlas:// links a widget, a control or the Live Activity opens. Anything may open a link, so a path has to be one of the
  // open repositories and a pull request has to be a web address.
  func handle(_ url: URL) {
    guard url.scheme == "gitatlas", let route = url.host else { return }
    let items = URLComponents(url: url, resolvingAgainstBaseURL: false)?.queryItems ?? []
    func value(_ key: String) -> String? { items.first { $0.name == key }?.value }
    func repoPath() -> String? { value("path").flatMap { path in repos.contains { $0.path == path } ? path : nil } }
    switch route {
    case "pulls":
      place = .pulls(.needsYou)
      showWindow()
    case "inbox":
      place = .inbox(.unread)
      showWindow()
    case "pull":
      if let link = value("url"), link.hasPrefix("https://") || link.hasPrefix("http://") { open(.pull(url: link)) }
    case "changes":
      if let path = repoPath() { open(.changes(repoPath: path)) } else { showWindow() }
    case "graph":
      if let path = repoPath() { open(.graph(repoPath: path)) } else { showWindow() }
    case "editor":
      if let path = repoPath() { open(.editor(repoPath: path)) }
    case "fetch-all":
      Task { await fetchAll() }
    default:
      showWindow()
    }
  }

  func fetchAll() async {
    for repo in repos { await repo.fetch() }
  }
}
