import Foundation

// One file of a pull request with the patch GitHub gives for it. GitHub leaves `patch` out for a binary file and for one that is too large.
public struct PullFilePatch: Sendable, Equatable, Identifiable {
  public var path: String
  public var oldPath: String?
  public var status: ChangeStatus
  public var additions: Int
  public var deletions: Int
  public var patch: String?
  public var id: String { path }

  public var change: FileChange { FileChange(path: path, oldPath: oldPath, status: status, additions: additions, deletions: deletions) }

  // The patch as the diff panel shows a file. Without a patch it says why there is nothing to show.
  public var diff: FileDiff {
    guard let patch, !patch.isEmpty else {
      var empty = FileDiff(path: path, oldPath: oldPath)
      empty.additions = additions
      empty.deletions = deletions
      empty.note = additions + deletions == 0 ? String(localized: "This file has no line changes, or it is binary.", bundle: .module) : String(localized: "GitHub does not send the diff of this file, because it is too large. Open the pull request on GitHub to see it.", bundle: .module)
      return empty
    }
    var parsed = parseDiff(patch, path: path, oldPath: oldPath)
    parsed.additions = additions
    parsed.deletions = deletions
    return parsed
  }
}

// A hundred files a page, up to this many pages. GitHub returns at most 3000 files for a pull request.
let maxPatchPages = 5

private func patchFile(_ node: JSON) -> PullFilePatch? {
  guard let path = node["filename"].string else { return nil }
  let status: ChangeStatus = switch node["status"].string {
  case "added": .A
  case "removed": .D
  case "renamed": .R
  case "copied": .C
  case "changed": .T
  default: .M
  }
  return PullFilePatch(path: path, oldPath: node["previous_filename"].string, status: status, additions: node["additions"].int ?? 0,
                       deletions: node["deletions"].int ?? 0, patch: node["patch"].string)
}

public func mapPullFilePatches(_ body: JSON) -> [PullFilePatch] { body.array.compactMap(patchFile) }

// Read when a file of the pull request is opened, not with the inspector: the patches are the heavy part.
public func fetchPullFilePatches(_ client: GitHubClient, repo: String, number: Int) async throws -> [PullFilePatch] {
  var files: [PullFilePatch] = []
  var url: URL? = client.resolve("/repos/\(repo)/pulls/\(number)/files?per_page=100")
  var pages = 0
  while let page = url, pages < maxPatchPages {
    let result = try await client.restGet(page)
    files += mapPullFilePatches(result.body)
    url = result.next
    pages += 1
  }
  return files
}
