import Foundation
import Testing
@testable import GitAtlasKit

// tools/dump-copilot.mts: the extension's own Copilot code on fixed input.
private enum CopilotDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-copilot.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/copilot/prompt.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()
}

private func fitted(_ json: JSON) -> FittedPatches {
  FittedPatches(text: json["text"].string ?? "", shown: json["shown"].int ?? -1, omitted: json["omitted"].int ?? -1)
}

private func reason(_ text: String) -> LeftOutReason? { LeftOutReason(rawValue: text) }

@Suite(.callsNode)
struct CopilotParityTests {
  @Test(.enabled(if: CopilotDump.available, "node or the extension is not available")) func theDiffIsSplitAndFittedLikeTheExtension() {
    let result = CopilotDump.result
    let split = splitPatch(result["diff"].string ?? "")
    #expect(split.map(\.header) == result["split"].array.map { $0["header"].string ?? "" })
    #expect(split.map(\.patch) == result["split"].array.map { $0["patch"].string ?? "" })
    #expect(result["fits"].array.count == 4)
    for item in result["fits"].array {
      let mine = fitPatches(split, budget: item["budget"].int ?? 0, perFile: item["perFile"].int ?? 0)
      #expect(mine == fitted(item["result"]), "budget \(item["budget"].int ?? 0), per file \(item["perFile"].int ?? 0)")
    }
  }

  @Test(.enabled(if: CopilotDump.available, "node or the extension is not available")) func promptsMatchTheExtension() {
    let prompts = CopilotDump.result["prompts"].array
    #expect(prompts.count == 5)
    for (index, item) in prompts.enumerated() {
      let input = item["input"]
      let mine = buildCommitPrompt(
        PromptInput(
          branch: input["branch"].string, recent: input["recent"].array.compactMap(\.string), files: input["files"].array.compactMap(\.string),
          patches: fitted(input["patches"]), amending: input["amending"].string))
      #expect(mine == item["prompt"].string, "prompt \(index)")
    }
  }

  @Test(.enabled(if: CopilotDump.available, "node or the extension is not available")) func repliesAreCleanedLikeTheExtension() {
    let replies = CopilotDump.result["replies"].array
    #expect(replies.count >= 18)
    for item in replies {
      let reply = item["reply"].string ?? ""
      #expect(cleanCommitMessage(reply) == item["clean"].string, "reply \(reply.debugDescription)")
    }
  }

  @Test(.enabled(if: CopilotDump.available, "node or the extension is not available")) func leftOutFilesMatchTheExtension() {
    for item in CopilotDump.result["paths"].array {
      let path = item["path"].string ?? ""
      #expect(leftOutReason(path)?.rawValue == item["reason"].string, "path \(path)")
    }
    for item in CopilotDump.result["texts"].array {
      #expect(leftOutText(item["reasons"].array.compactMap { $0.string.flatMap(reason) }) == item["text"].string, "reasons \(item["reasons"].array.compactMap(\.string))")
    }
  }
}
