import Foundation
import Testing
@testable import GitAtlasKit

// tools/dump-notes.mts: the extension's own release notes code on fixed commits and options.
private enum NotesDump {
  static let script = ExtensionDump.project.appendingPathComponent("tools/dump-notes.mts").path

  static let available: Bool = {
    guard FileManager.default.fileExists(atPath: ExtensionDump.extensionFolder + "/src/core/notes/markdown.ts"),
      let version = try? ExtensionDump.node(["--version"]) else { return false }
    return version.0 == 0
  }()

  static let result: JSON = {
    let (code, data) = (try? ExtensionDump.node([script], env: ["GIT_ATLAS_EXTENSION": ExtensionDump.extensionFolder])) ?? (1, Data())
    guard code == 0, let json = try? JSON(data: data) else { return .null }
    return json
  }()
}

private func commit(_ json: JSON) -> CommitWithBody {
  let record = CommitRecord(
    hash: json["hash"].string ?? "", parents: json["parents"].array.compactMap(\.string), authorName: json["authorName"].string ?? "",
    authorEmail: json["authorEmail"].string ?? "", authorTime: json["authorTime"].int ?? 0, subject: json["subject"].string ?? "")
  return CommitWithBody(record: record, body: json["body"].string ?? "")
}

private func block(_ block: NotesBlock) -> JSON {
  switch block {
  case .title(let text): .object(["kind": .string("title"), "text": .string(text)])
  case .heading(let text): .object(["kind": .string("heading"), "text": .string(text)])
  case .item(let text, let body): .object(["kind": .string("item"), "text": .string(text), "body": .array(body.map(JSON.string))])
  }
}

private func span(_ span: CodeSpan) -> JSON { .object(["text": .string(span.text), "code": .bool(span.code)]) }

@Suite(.callsNode)
struct NotesParityTests {
  @Test(.enabled(if: NotesDump.available, "node or the extension is not available")) func everyCaseWritesTheSameNotesAsTheExtension() throws {
    let cases = NotesDump.result["cases"].array
    #expect(cases.count >= 12)
    for item in cases {
      let name = item["name"].string ?? "?"
      let options = NotesOptions(
        group: NotesGroup(rawValue: item["options"]["group"].string ?? "") ?? .none, hash: item["options"]["hash"] == .bool(true),
        author: item["options"]["author"] == .bool(true), body: item["options"]["body"] == .bool(true))
      let truncated = item["truncated"] == .bool(true)
      let data = NotesData(from: "v1.0", to: "main", commits: item["commits"].array.map(commit), truncated: truncated)
      let mine = buildReleaseNotes(data, options)
      let theirs = item["result"]
      #expect(.string(mine.markdown) == theirs["markdown"], "\(name): markdown differs:\n\(mine.markdown)\nvs\n\(theirs["markdown"].string ?? "")")
      #expect(mine.lines == theirs["lines"].int, "\(name): lines")
      let summary = theirs["summary"]
      #expect([mine.summary.commits, mine.summary.changes, mine.summary.pullRequests, mine.summary.authors] == ["commits", "changes", "pullRequests", "authors"].map { summary[$0].int ?? -1 }, "\(name): summary")
      #expect(describeNotes(mine.summary, options.group, truncated: truncated) == item["describe"].array.compactMap(\.string), "\(name): describe")
      #expect(JSON.array(parseNotes(mine.markdown).map(block)) == .array(item["blocks"].array), "\(name): blocks")
    }
  }

  @Test(.enabled(if: NotesDump.available, "node or the extension is not available")) func codeSpansAndShortNamesMatchTheExtension() {
    for item in NotesDump.result["spans"].array {
      let text = item["text"].string ?? ""
      #expect(JSON.array(codeSpans(text).map(span)) == .array(item["spans"].array), "spans of \(text)")
    }
    for item in NotesDump.result["names"].array {
      let name = item["name"].string ?? ""
      #expect(shortName(of: name) == item["short"].string, "short name of '\(name)'")
    }
  }

  @Test func theRangeIsReadFromGitNewestFirst() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base", file: "a.txt", text: "a\n")
    try await repo.sh("tag", "v1")
    try await repo.commit("one", file: "b.txt", text: "b\n")
    try await repo.commit("two", file: "c.txt", text: "c\n")
    let data = try await readNotes(repo.git, from: "v1", to: "HEAD")
    #expect(data.commits.map(\.record.subject) == ["two", "one"])
    #expect(!data.truncated)
    #expect(try await readNotes(repo.git, from: "HEAD", to: "HEAD").commits.isEmpty)
  }
}
