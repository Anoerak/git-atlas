import Foundation
import Testing
@testable import GitAtlasKit

private func ours(_ rows: [TreeRow]) -> [String] {
  rows.map { row in
    switch row.node {
    case .dir(let dir): "\(row.depth) d \(dir.name) \(dir.path) \(dir.fileIndexes.map(String.init).joined(separator: ",")) \(dir.additions.map(String.init) ?? "-") \(dir.deletions.map(String.init) ?? "-")"
    case .file(let file): "\(row.depth) f \(file.index)"
    }
  }
}

private func strings(_ json: JSON) -> [String] { json.array.compactMap(\.string) }

// The first place two lists differ, so a failure says where.
private func firstDifference(_ ours: [String], _ theirs: [String]) -> String {
  for index in 0..<max(ours.count, theirs.count) where (index < ours.count ? ours[index] : "<none>") != (index < theirs.count ? theirs[index] : "<none>") {
    return "row \(index): ours \(index < ours.count ? ours[index] : "<none>"), theirs \(index < theirs.count ? theirs[index] : "<none>")"
  }
  return "equal"
}

private func change(_ path: String, _ added: Int? = nil, _ removed: Int? = nil) -> FileChange {
  FileChange(path: path, oldPath: nil, status: .M, additions: added, deletions: removed)
}

private func folder(_ tree: [TreeNode], _ index: Int) -> DirNode? {
  if case .dir(let dir) = tree[index] { dir } else { nil }
}

// The folder tree equals what the Git Atlas extension's own code builds from the same files.
@Suite(.callsNode, .enabled(if: FileTreeDump.available, "needs node and the git-atlas extension next to this project"))
struct FileTreeParityTests {
  private let dump = FileTreeDump.result
  private var files: [FileChange] { dump["entries"].array.map { change($0.array[0].string ?? "", $0.array[1].int, $0.array[2].int) } }

  @Test func theDumpRan() { #expect(dump.isObject && files.count == 22) }

  @Test func theWholeTreeMatches() {
    let rows = ours(visibleRows(buildFileTree(files), isFolded: { _ in false }))
    #expect(rows == strings(dump["open"]), "\(firstDifference(rows, strings(dump["open"])))")
  }

  @Test func foldedFoldersHideTheirRowsAndKeepTheirTotals() {
    let folded: Set<String> = ["src/rate-limit/", "docs/guide/"]
    let rows = visibleRows(buildFileTree(files), isFolded: { folded.contains($0.path) })
    #expect(ours(rows) == strings(dump["folded"]))
    #expect(rows.count < visibleRows(buildFileTree(files), isFolded: { _ in false }).count)
  }

  @Test func everyFolderPathMatches() {
    let paths = dirPaths(buildFileTree(files))
    #expect(paths == strings(dump["folders"]), "\(firstDifference(paths, strings(dump["folders"])))")
  }
}

@Suite struct FileTreeTests {
  @Test func aChainOfSingleFoldersIsOneRowExceptAtTheTop() {
    let tree = buildFileTree([change("a/b/c/only.ts"), change("top.ts")])
    #expect(folder(tree, 0)?.name == "a/b/c" && folder(tree, 0)?.path == "a/b/c/" && folder(tree, 0)?.fileIndexes == [0])
  }

  @Test func aFolderWithAFileAndAFolderIsNotMerged() {
    let tree = buildFileTree([change("src/a.ts"), change("src/deep/b.ts")])
    #expect(folder(tree, 0)?.name == "src" && folder(tree, 0)?.children.count == 2)
  }

  @Test func totalsSkipFilesWithoutCountsAndStayNilWhenNoneHaveThem() {
    let tree = buildFileTree([change("x/a.ts", 3, 1), change("x/b.png"), change("y/c.png")])
    #expect(folder(tree, 0)?.additions == 3 && folder(tree, 0)?.deletions == 1)
    #expect(folder(tree, 1) != nil && folder(tree, 1)?.additions == nil && folder(tree, 1)?.deletions == nil)
  }

  @Test func rowsListFoldersBeforeFilesAndNumbersByValue() {
    let rows = visibleRows(buildFileTree([change("b.ts"), change("2.ts"), change("10.ts"), change("d/x.ts")]), isFolded: { _ in false })
    #expect(rows.map(\.id) == ["d:d/", "f:3", "f:1", "f:2", "f:0"])
  }

  @Test func folderKeysAreScoped() {
    #expect(dirKey(scope: "staged", path: "src/") == "staged|src/")
  }
}
