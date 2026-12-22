import AppKit
import GitAtlasKit

extension AppModel {
  // Where a notification, a card button or a notch row goes.
  func open(_ target: NotificationTarget) {
    switch target {
    case .changes(let path):
      show(repoAt: path)
      section = .changes
      showWindow()
    case .graph(let path):
      show(repoAt: path)
      showWindow()
    case .editor(let path):
      if let url = URL(string: "vscode://file" + (path.addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) ?? path)) { NSWorkspace.shared.open(url) }
    case .pull(let url):
      place = .pulls(.allOpen)
      github.selectedPull = url
      github.revealTick += 1
      showWindow()
    case .web(let url):
      if let link = URL(string: url), link.scheme == "https" || link.scheme == "http" { NSWorkspace.shared.open(link) }
    }
  }
}
