import Foundation

// The repositories of one window, in the order of its list, and the one that was shown. A repository is in one window only.
public struct WindowLayout: Equatable, Sendable {
  public var paths: [String]
  public var selected: String?

  public init(paths: [String] = [], selected: String? = nil) {
    self.paths = paths
    self.selected = selected
  }

  private static let windows = "windows"

  // What was saved; a list from before the app had several windows is one window.
  public static func saved(in store: UserDefaults) -> [WindowLayout] {
    if let entries = store.array(forKey: windows) as? [[String: Any]] {
      return entries.map { WindowLayout(paths: $0["paths"] as? [String] ?? [], selected: $0["selected"] as? String) }
    }
    return [WindowLayout(paths: store.stringArray(forKey: "repositories") ?? [], selected: store.string(forKey: "selectedRepository"))]
  }

  // An empty window is not worth opening again.
  public static func save(_ layouts: [WindowLayout], in store: UserDefaults) {
    store.set(layouts.filter { !$0.paths.isEmpty }.map { layout in
      var entry: [String: Any] = ["paths": layout.paths]
      entry["selected"] = layout.selected
      return entry
    }, forKey: windows)
  }

  // What to open at a start: folders that are still there, each in the first window that names it, and no window left empty.
  public static func usable(_ layouts: [WindowLayout], exists: (String) -> Bool) -> [WindowLayout] {
    var seen = Set<String>()
    return layouts.compactMap { layout in
      let paths = layout.paths.filter { exists($0) && seen.insert($0).inserted }
      guard !paths.isEmpty else { return nil }
      return WindowLayout(paths: paths, selected: layout.selected.flatMap { paths.contains($0) ? $0 : nil } ?? paths.first)
    }
  }

  // Closing a window forgets its repositories, unless the app is quitting or it was the last one.
  public static func forgetsClosedWindow(quitting: Bool, others: Int) -> Bool { !quitting && others > 0 }
}
