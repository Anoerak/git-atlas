import Foundation
import Testing
@testable import GitAtlasKit

struct FindRepositoriesTests {
  private func tree(_ paths: [String]) throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("find-repos-\(UUID().uuidString)")
    for path in paths { try FileManager.default.createDirectory(at: root.appendingPathComponent(path), withIntermediateDirectories: true) }
    return root
  }

  @Test func findsRepositoriesAtTheLevelsAskedFor() throws {
    let root = try tree(["a/.git", "b/c/.git", "b/plain", "d/e/f/g/.git", "node_modules/x/.git", ".hidden/y/.git", "worktree"])
    defer { try? FileManager.default.removeItem(at: root) }
    // A worktree has a .git file, not a folder.
    FileManager.default.createFile(atPath: root.appendingPathComponent("worktree/.git").path, contents: Data("gitdir: ../x".utf8))
    // Relative to the test's own folder, whatever symbolic link the system temporary folder sits behind.
    let names = findRepositories(under: root, depth: 2).map { $0.path.components(separatedBy: root.lastPathComponent + "/").last ?? "" }
    #expect(names == ["a", "b/c", "worktree"])
    // g is four levels down.
    #expect(findRepositories(under: root, depth: 3).count == 3)
    #expect(findRepositories(under: root, depth: 4).map(\.lastPathComponent).contains("g"))
  }

  @Test func aFolderThatIsARepositoryIsNotSearchedBelow() throws {
    let root = try tree([".git", "inner/.git"])
    defer { try? FileManager.default.removeItem(at: root) }
    let found = findRepositories(under: root)
    #expect(found.count == 1 && found[0].lastPathComponent == root.lastPathComponent)
  }
}
