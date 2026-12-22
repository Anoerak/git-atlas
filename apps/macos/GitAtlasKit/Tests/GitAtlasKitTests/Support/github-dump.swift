import Foundation
@testable import GitAtlasKit

// Runs tools/dump-github.mts: the PR Overview extension's own code on the invented board data.
enum GithubDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-github.mts").path
  static let extensionFolder = ProcessInfo.processInfo.environment["PR_OVERVIEW_EXTENSION"]
    ?? ExtensionDump.project.deletingLastPathComponent().appendingPathComponent("VSCode extensions/pr-overview").path

  // False where node or the extension is missing, so those tests are skipped and say so.
  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: extensionFolder + "/src/core/github/pull-request-mapper.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["PR_OVERVIEW_EXTENSION": extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()

  static let now = parseTimestamp("2026-12-16T09:00:00Z")!

  static func decode<T: Decodable>(_ type: T.Type, _ json: JSON) throws -> T { try JSONDecoder().decode(type, from: try json.data()) }
}

extension PrView {
  init(json: JSON) {
    self.init()
    attentionOnly = json["attentionOnly"].bool == true
    checks = json["checks"].array.compactMap { $0.string.flatMap(ChecksState.init) }
    reviews = json["reviews"].array.compactMap { $0.string.flatMap(ReviewState.init) }
    repos = json["repos"].array.compactMap(\.string)
    authors = json["authors"].array.compactMap(\.string)
  }
}

extension NotificationView {
  init(json: JSON) {
    self.init()
    unreadOnly = json["unreadOnly"].bool == true
    reasons = json["reasons"].array.compactMap(\.string)
    types = json["types"].array.compactMap(\.string)
    repos = json["repos"].array.compactMap(\.string)
  }
}
