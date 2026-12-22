import Foundation

// The git repositories under a folder, found without running git: a folder with a `.git` inside is one, and nothing below it is searched.
// Hidden folders and the usual heavy ones are skipped, and `depth` counts the levels below the folder itself.
public func findRepositories(under root: URL, depth: Int = 3) -> [URL] {
  let skipped: Set<String> = ["node_modules", "Pods", "DerivedData", "build", "target", "vendor"]
  let manager = FileManager.default
  var found: [URL] = []
  func visit(_ folder: URL, _ left: Int) {
    if manager.fileExists(atPath: folder.appendingPathComponent(".git").path) {
      found.append(folder)
      return
    }
    guard left > 0, let children = try? manager.contentsOfDirectory(at: folder, includingPropertiesForKeys: [.isDirectoryKey], options: [.skipsHiddenFiles]) else { return }
    for child in children.sorted(by: { $0.lastPathComponent.localizedStandardCompare($1.lastPathComponent) == .orderedAscending }) {
      guard (try? child.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true, !skipped.contains(child.lastPathComponent) else { continue }
      visit(child, left - 1)
    }
  }
  visit(root, depth)
  return found
}
