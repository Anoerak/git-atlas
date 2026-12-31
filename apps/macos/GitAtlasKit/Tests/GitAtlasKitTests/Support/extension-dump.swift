import Foundation
import Testing
@testable import GitAtlasKit

struct ExtensionResult: Decodable {
  var graph: GraphData
  var status: StatusData
  var commits: [String: CommitView]
}

// Runs tools/dump-core.mts: the VS Code extension's own code on the same repository.
enum ExtensionDump {
  static let project = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
  static let script = project.appendingPathComponent("tools/dump-core.mts").path
  static let extensionFolder = ProcessInfo.processInfo.environment["GIT_ATLAS_EXTENSION"] ?? project.deletingLastPathComponent().appendingPathComponent("vscode").path

  static func node(_ args: [String], env: [String: String] = [:]) throws -> (Int32, Data) {
    // --version answers whether a test can run at all, which is asked before its traits apply.
    if args != ["--version"] && !CallsNode.active { Issue.record("add .callsNode to the suite or test that runs \(args)") }
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
    process.arguments = ["node", "--disable-warning=ExperimentalWarning", "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON"] + args
    process.environment = ProcessInfo.processInfo.environment.merging(env) { $1 }
    let out = Pipe()
    process.standardOutput = out
    process.standardError = FileHandle.nullDevice
    try process.run()
    let data = out.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()
    return (process.terminationStatus, data)
  }

  // False where node or the extension is missing, so those tests are skipped and say so.
  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: extensionFolder + "/src/host/git/read-graph.ts"),
      let version = try? node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static func run(_ repo: FixtureRepo, filter: GraphFilter, limit: Int, commits: [String] = []) throws -> ExtensionResult {
    try run(path: repo.path, env: FixtureRepo.env, filter: filter, limit: limit, commits: commits)
  }

  static func run(path: String, env: [String: String], filter: GraphFilter, limit: Int, commits: [String] = []) throws -> ExtensionResult {
    let filterJSON = String(decoding: try JSONEncoder().encode(filter), as: UTF8.self)
    let (code, data) = try node([script, path, filterJSON, String(limit), commits.joined(separator: ",")], env: env.merging(["GIT_ATLAS_EXTENSION": extensionFolder, "GIT_BINARY": "/usr/bin/git"]) { $1 })
    guard code == 0 else { throw NSError(domain: "ExtensionDump", code: Int(code)) }
    return try JSONDecoder().decode(ExtensionResult.self, from: data)
  }
}

// Runs tools/dump-tree.mts: the extension's file tree code on a fixed list of files.
enum FileTreeDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-tree.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/format/file-tree.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()
}

// Runs tools/dump-reflog.mts: the extension's reflog and undo code on a reflog text, at every point of the history.
enum ReflogDump {
  struct Answer: Decodable {
    var entries: [ReflogEntry]
    var plan: UndoPlan?
    var reason: String?
    var text: [String]
  }

  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-reflog.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/reflog/undo-plan.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static func run(text: String, current: String?) throws -> [Answer] {
    let file = (NSTemporaryDirectory() as NSString).appendingPathComponent("reflog-\(UUID().uuidString).txt")
    try text.write(toFile: file, atomically: true, encoding: .utf8)
    defer { try? FileManager.default.removeItem(atPath: file) }
    let (code, data) = try ExtensionDump.node([script, file, current ?? ""], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])
    guard code == 0 else { throw NSError(domain: "ReflogDump", code: Int(code)) }
    return try JSONDecoder().decode([Answer].self, from: data)
  }
}

// One pure function of the extension, called with JSON arguments: its result as a JSON value.
func extensionCall(_ module: String, _ function: String, _ args: [Any]) throws -> Any? {
  let json = String(decoding: try JSONSerialization.data(withJSONObject: args), as: UTF8.self)
  let (code, data) = try ExtensionDump.node([ExtensionDump.project.appendingPathComponent("tools/call-core.mts").path, module, function, json],
                                            env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])
  guard code == 0 else { throw NSError(domain: "extensionCall", code: Int(code)) }
  let value = try JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed)
  return value is NSNull ? nil : value
}

// Runs tools/dump-plans.mts: the extension's move and pick plan readers on one repository.
enum PlanDump {
  struct Answer: Decodable {
    var moves: [MovePlan]
    var picks: [PickPlan]
  }

  static func run(_ repo: FixtureRepo, moves: [(String, String)], picks: [(String, String)]) throws -> Answer {
    let query = try JSONSerialization.data(withJSONObject: ["moves": moves.map { [$0.0, $0.1] }, "picks": picks.map { [$0.0, $0.1] }])
    let script = ExtensionDump.project.appendingPathComponent("tools/dump-plans.mts").path
    let (code, data) = try ExtensionDump.node([script, repo.path, String(decoding: query, as: UTF8.self)],
                                              env: FixtureRepo.env.merging(["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder, "GIT_BINARY": "/usr/bin/git"]) { $1 })
    guard code == 0 else { throw NSError(domain: "PlanDump", code: Int(code)) }
    return try JSONDecoder().decode(Answer.self, from: data)
  }
}
