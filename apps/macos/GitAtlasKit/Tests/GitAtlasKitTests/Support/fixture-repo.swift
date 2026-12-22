import Foundation
@testable import GitAtlasKit

// A repository in a temporary folder, built with fixed names and dates so that two runs make the same history.
// The folder goes away with the object.
final class FixtureRepo: @unchecked Sendable {
  static let env: [String: String] = [
    "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null",
    "GIT_AUTHOR_NAME": "Ada Lovelace", "GIT_AUTHOR_EMAIL": "ada@example.com",
    "GIT_COMMITTER_NAME": "Ada Lovelace", "GIT_COMMITTER_EMAIL": "ada@example.com",
  ]

  let root: String
  let path: String
  let git: GitRunner
  private var clock = 1_700_000_000

  init(initialise: Bool = true) async throws {
    root = (NSTemporaryDirectory() as NSString).appendingPathComponent("gitatlas-\(UUID().uuidString)")
    path = (root as NSString).appendingPathComponent("repo")
    try FileManager.default.createDirectory(atPath: path, withIntermediateDirectories: true)
    git = GitRunner(cwd: path, extraEnv: Self.env)
    if initialise { try await sh("init", "-q", "-b", "main") }
  }

  deinit { try? FileManager.default.removeItem(atPath: root) }

  private func stamp() -> [String: String] {
    defer { clock += 60 }
    return ["GIT_AUTHOR_DATE": "\(clock) +0000", "GIT_COMMITTER_DATE": "\(clock) +0000"]
  }

  @discardableResult
  func sh(_ args: String..., in dir: String? = nil) async throws -> String {
    let runner = dir.map { GitRunner(cwd: $0, extraEnv: Self.env) } ?? git
    return try await runner.run(args, env: stamp())
  }

  // For commands that are meant to stop on a conflict.
  func attempt(_ args: String...) async { _ = try? await git.run(args, env: stamp()) }

  func write(_ file: String, _ text: String, in dir: String? = nil) throws {
    let url = URL(fileURLWithPath: dir ?? path).appendingPathComponent(file)
    try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try text.write(to: url, atomically: true, encoding: .utf8)
  }

  func commit(_ message: String, file: String? = nil, text: String? = nil, in dir: String? = nil) async throws {
    try write(file ?? message.replacingOccurrences(of: " ", with: "-") + ".txt", text ?? message + "\n", in: dir)
    try await sh("add", "-A", in: dir)
    try await sh("commit", "-q", "-m", message, in: dir)
  }
}
