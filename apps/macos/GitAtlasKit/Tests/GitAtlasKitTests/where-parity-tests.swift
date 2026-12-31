import Foundation
import Testing
@testable import GitAtlasKit

// tools/dump-where.mts: the extension's own "where did this go" code on fixed facts.
private enum WhereDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-where.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/tree/where.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()
}

private func commit(_ json: JSON) -> WhereCommit {
  WhereCommit(hash: json["hash"].string ?? "", subject: json["subject"].string ?? "", author: json["author"].string ?? "", time: json["time"].int ?? 0)
}

private func tag(_ json: JSON) -> WhereTag { WhereTag(name: json["name"].string ?? "", time: json["time"].int ?? 0) }

private func facts(_ json: JSON) -> WhereFacts {
  WhereFacts(
    commit: commit(json["commit"]), base: json["base"].string, inBase: json["inBase"] == .bool(true), direct: json["direct"] == .bool(true),
    writtenOn: json["writtenOn"].string, merge: json["merge"] == .null ? nil : commit(json["merge"]),
    reached: json["reached"].array.map { WhereReach(branch: $0["branch"].string ?? "", via: commit($0["via"])) },
    have: json["have"].array.compactMap(\.string), missing: json["missing"].array.compactMap(\.string), tags: json["tags"].array.map(tag),
    latestTag: json["latestTag"] == .null ? nil : tag(json["latestTag"]))
}

private func step(_ step: WhereStep) -> JSON {
  .object(["strong": .string(step.strong), "rest": .string(step.rest), "chip": step.chip.map(JSON.string) ?? .null, "detail": .string(step.detail), "pending": .bool(step.pending)])
}

@Suite(.callsNode)
struct WhereParityTests {
  @Test(.enabled(if: WhereDump.available, "node or the extension is not available")) func everyCaseTellsTheSameStoryAsTheExtension() {
    let now = WhereDump.result["now"].int ?? 0
    let cases = WhereDump.result["cases"].array
    #expect(cases.count >= 7)
    for item in cases {
      let name = item["name"].string ?? "?"
      let mine = buildWhere(facts(item["facts"]), now: now)
      let theirs = item["data"]
      #expect(JSON.array(mine.steps.map(step)) == .array(theirs["steps"].array), "\(name): steps differ:\n\(mine.text)\nvs\n\(theirs["text"].string ?? "")")
      #expect(JSON.string(mine.text) == theirs["text"], "\(name): text")
      #expect(mine.stats.branches == theirs["stats"]["branches"].int, "\(name): branches")
      #expect(mine.stats.tags == theirs["stats"]["tags"].int, "\(name): tags")
      #expect(mine.stats.pullRequest == theirs["stats"]["pullRequest"].int, "\(name): pull request")
      #expect([mine.hash, mine.subject, mine.author] == ["hash", "subject", "author"].map { theirs[$0].string ?? "" }, "\(name): header")
    }
  }

  @Test(.enabled(if: WhereDump.available, "node or the extension is not available")) func relativeTimesMatchTheExtension() {
    let now = WhereDump.result["now"].int ?? 0
    let times = WhereDump.result["times"].array
    #expect(times.count >= 20)
    for item in times {
      let elapsed = item["elapsed"].int ?? 0
      #expect(relativeTime(now - elapsed, now: now) == item["text"].string, "\(elapsed) seconds ago")
    }
  }
}
