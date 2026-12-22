import Foundation

// Fetch and pull both rewrite FETCH_HEAD, even when nothing new arrived.
func readFetchedAt(_ git: GitRunner) async -> Double? {
  guard let path = await git.probe(["rev-parse", "--git-path", "FETCH_HEAD"])?.trimmingCharacters(in: .whitespacesAndNewlines), !path.isEmpty else { return nil }
  let url = URL(fileURLWithPath: path, relativeTo: URL(fileURLWithPath: git.cwd, isDirectory: true))
  guard let date = (try? FileManager.default.attributesOfItem(atPath: url.path))?[.modificationDate] as? Date else { return nil }
  return date.timeIntervalSince1970 * 1000
}
