import AppKit
import GitAtlasKit

extension AppModel {
  // Where a notification, a card button or a notch row goes: the window that has the repository, else this one.
  func open(_ target: NotificationTarget) {
    switch target {
    case .changes(let path):
      show(repoAt: path)
      let model = hub.window(with: path) ?? self
      model.section = .changes
      model.showWindow()
    case .graph(let path):
      show(repoAt: path)
      (hub.window(with: path) ?? self).showWindow()
    case .editor(let path):
      if let url = URL(string: "vscode://file" + (path.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? path)) { NSWorkspace.shared.open(url) }
    case .pull(let url):
      place = .pulls(.allOpen)
      pages.selectedPull = url
      pages.revealTick += 1
      showWindow()
    case .web(let url):
      if let link = URL(string: url), link.scheme == "https" || link.scheme == "http" { NSWorkspace.shared.open(link) }
    }
  }
}
