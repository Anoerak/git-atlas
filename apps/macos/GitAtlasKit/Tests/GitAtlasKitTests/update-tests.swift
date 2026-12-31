import CryptoKit
import Foundation
import Testing
@testable import GitAtlasKit

private let zip = Data("a stand-in for the app".utf8)
private let digest = SHA256.hash(data: zip).map { String(format: "%02x", $0) }.joined()

private func release(_ tag: String, _ assets: [(name: String, size: Int, digest: String?)], draft: Bool = false, prerelease: Bool = false) -> String {
  let listed = assets.map { "{\"name\":\"\($0.name)\",\"size\":\($0.size)\($0.digest.map { ",\"digest\":\"\($0)\"" } ?? "")}" }
  return "{\"tag_name\":\"\(tag)\",\"draft\":\(draft),\"prerelease\":\(prerelease),\"assets\":[\(listed.joined(separator: ","))]}"
}

private func found(_ releases: [String], running: String = "1.0.0") throws -> AppUpdate? {
  newestUpdate(in: try JSON(data: Data("[\(releases.joined(separator: ","))]".utf8)), running: running)
}

private func scratch() throws -> URL {
  let folder = FileManager.default.temporaryDirectory.appendingPathComponent("update-\(UUID().uuidString)")
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  return folder
}

private func update(sha256: String? = digest, size: Int = zip.count) -> AppUpdate {
  AppUpdate(version: "1.1.0", file: "GitAtlas-1.1.0.zip", size: size, sha256: sha256,
            download: URL(string: "https://github.com/Anoerak/git-atlas/releases/download/macos-v1.1.0/GitAtlas-1.1.0.zip")!,
            page: URL(string: "https://github.com/Anoerak/git-atlas/releases/tag/macos-v1.1.0")!)
}

private func serving(_ body: Data, status: Int = 200) -> StubTransport {
  StubTransport { _, _ in HTTPResult(status: status, headers: [:], body: body) }
}

@Suite struct UpdateTests {
  @Test func theNewestStableMacReleaseWithTheFileIsOffered() throws {
    let file = [(name: "GitAtlas-1.10.0.zip", size: 10, digest: Optional("sha256:\(digest)"))]
    let update = try found([
      release("macos-v1.2.0", [("GitAtlas-1.2.0.zip", 10, nil)]),
      release("macos-v1.10.0", file),
      release("macos-v2.0.0", [("GitAtlas-2.0.0.zip", 10, nil)], draft: true),
      release("macos-v3.0.0", [("GitAtlas-3.0.0.zip", 10, nil)], prerelease: true),
      release("linux-v4.0.0", [("GitAtlas-4.0.0.zip", 10, nil)]),
      // No download, only a build that was not notarized.
      release("macos-v5.0.0", [("GitAtlas-5.0.0-unnotarized.zip", 10, nil)]),
      release("macos-v6.0.0", [("GitAtlas-6.0.0.zip", largestUpdate + 1, nil)]),
    ])
    #expect(update?.version == "1.10.0")
    #expect(update?.sha256 == digest)
    #expect(update?.download.absoluteString == "https://github.com/Anoerak/git-atlas/releases/download/macos-v1.10.0/GitAtlas-1.10.0.zip")
    #expect(update?.page.absoluteString == "https://github.com/Anoerak/git-atlas/releases/tag/macos-v1.10.0")
  }

  @Test func onlyAHigherVersionIsNewer() throws {
    let one = [release("macos-v1.0.0", [("GitAtlas-1.0.0.zip", 10, nil)])]
    #expect(try found(one, running: "0.1.0")?.version == "1.0.0")
    #expect(try found(one, running: "1.0.0") == nil)
    #expect(try found(one, running: "1.0.1") == nil)
    // A running version or a tag that is not three numbers says nothing.
    #expect(try found(one, running: "dev") == nil)
    #expect(try found([release("macos-v2.0", [("GitAtlas-2.0.zip", 10, nil)])]) == nil)
    #expect(try found([release("macos-v2.0.0/..", [("GitAtlas-2.0.0.zip", 10, nil)])]) == nil)
  }

  @Test func whatWasFoundIsComparedAgainAfterARestart() throws {
    #expect(isNewerVersion("1.1.0", than: "1.0.9"))
    #expect(!isNewerVersion("1.1.0", than: "1.1.0"))
    #expect(!isNewerVersion("1.1.0", than: ""))
    #expect(try JSONDecoder().decode(AppUpdate.self, from: JSONEncoder().encode(update())) == update())
  }

  @Test func theCheckSendsNoToken() async throws {
    let transport = serving(Data("[\(release("macos-v1.1.0", [("GitAtlas-1.1.0.zip", 10, nil)]))]".utf8))
    #expect(try await checkForUpdate(running: "1.0.0", transport: transport)?.version == "1.1.0")
    let request = try #require(transport.requests.first)
    #expect(request.url?.absoluteString == "https://api.github.com/repos/Anoerak/git-atlas/releases?per_page=100")
    #expect(request.value(forHTTPHeaderField: "Authorization") == nil)
    await #expect(throws: GitHubError.self) { try await checkForUpdate(running: "1.0.0", transport: serving(Data(), status: 500)) }
  }

  @Test func aDayBetweenChecks() {
    let now = Date(timeIntervalSince1970: 1_800_000_000)
    #expect(updateIsDue(now: now, last: nil))
    #expect(updateIsDue(now: now, last: now.addingTimeInterval(-24 * 3600)))
    #expect(!updateIsDue(now: now, last: now.addingTimeInterval(-24 * 3600 + 1)))
    #expect(updateIsDue(now: now, last: now.addingTimeInterval(60)))
  }

  @Test func aMatchingFileIsKeptAndMarkedAsDownloaded() async throws {
    let folder = try scratch()
    defer { try? FileManager.default.removeItem(at: folder) }
    let saved = try await downloadUpdate(update(), into: folder, transport: serving(zip))
    #expect(saved.lastPathComponent == "GitAtlas-1.1.0.zip")
    #expect(try Data(contentsOf: saved) == zip)
    #expect(try saved.resourceValues(forKeys: [.quarantinePropertiesKey]).quarantineProperties != nil)
    // The same file again is not fetched twice.
    let unused = serving(Data(), status: 500)
    #expect(try await downloadUpdate(update(), into: folder, transport: unused) == saved)
    #expect(unused.requests.isEmpty)
  }

  @Test func anotherFileOfThatNameStays() async throws {
    let folder = try scratch()
    defer { try? FileManager.default.removeItem(at: folder) }
    try Data("mine".utf8).write(to: folder.appendingPathComponent("GitAtlas-1.1.0.zip"))
    let saved = try await downloadUpdate(update(), into: folder, transport: serving(zip))
    #expect(saved.lastPathComponent == "GitAtlas-1.1.0 (2).zip")
    #expect(try String(contentsOf: folder.appendingPathComponent("GitAtlas-1.1.0.zip"), encoding: .utf8) == "mine")
  }

  @Test func aFileThatDoesNotMatchIsNotKept() async throws {
    let folder = try scratch()
    defer { try? FileManager.default.removeItem(at: folder) }
    for wrong in [update(sha256: String(repeating: "0", count: 64)), update(size: zip.count + 1), update(sha256: nil)] {
      await #expect(throws: GitHubError.self) { try await downloadUpdate(wrong, into: folder, transport: serving(zip)) }
    }
    #expect(try FileManager.default.contentsOfDirectory(atPath: folder.path).isEmpty)
  }
}
