import Foundation
import Testing
@testable import GitAtlasKit

private func page(_ paths: [String], next: String?) -> String {
  let nodes = paths.map { #"{"path":"\#($0)","additions":3,"deletions":1,"changeType":"MODIFIED"}"# }.joined(separator: ",")
  let cursor = next.map { #""\#($0)""# } ?? "null"
  return #"{"nodes":[\#(nodes)],"pageInfo":{"hasNextPage":\#(next != nil),"endCursor":\#(cursor)}}"#
}

private func detailWith(files: String) -> String {
  #"{"data":{"repository":{"pullRequest":{"number":7,"url":"https://github.com/a/b/pull/7","state":"OPEN","changedFiles":3,"files":\#(files)}}}}"#
}

private func moreWith(files: String) -> String { #"{"data":{"repository":{"pullRequest":{"files":\#(files)}}}}"# }

@Suite struct ChangedFileTests {
  @Test func everyChangeTypeBecomesAStatusLetter() throws {
    let nodes = [("ADDED", ChangeStatus.A), ("DELETED", .D), ("RENAMED", .R), ("COPIED", .C), ("CHANGED", .T), ("MODIFIED", .M), ("SOMETHING_NEW", .M)]
    let list = nodes.map { #"{"path":"f-\#($0.0)","additions":2,"deletions":5,"changeType":"\#($0.0)"}"# }.joined(separator: ",")
    let node = try JSON(data: Data(#"{"number":1,"url":"u","files":{"nodes":[\#(list)]}}"#.utf8))
    let files = try #require(mapPullRequestDetail(node, repo: "a/b")).files
    #expect(files.map(\.status) == nodes.map(\.1))
    #expect(files.allSatisfy { $0.additions == 2 && $0.deletions == 5 && $0.oldPath == nil })
  }

  @Test func aNodeWithoutAPathIsDroppedAndNoFilesIsAnEmptyList() throws {
    let node = try JSON(data: Data(#"{"number":1,"url":"u","files":{"nodes":[{"additions":1},{"path":"a.ts","changeType":"ADDED"}]}}"#.utf8))
    let files = try #require(mapPullRequestDetail(node, repo: "a/b")).files
    #expect(files.map(\.path) == ["a.ts"] && files[0].additions == nil)
    #expect(try #require(mapPullRequestDetail(try JSON(data: Data(#"{"number":1,"url":"u"}"#.utf8)), repo: "a/b")).files.isEmpty)
  }

  @Test func laterPagesAreReadWithTheCursorAndOnlyAskForFiles() async throws {
    let transport = StubTransport { _, call in
      json(call == 1 ? detailWith(files: page(["a.ts", "b.ts"], next: "c1")) : moreWith(files: page(["c.ts"], next: nil)))
    }
    let detail = try #require(try await fetchPullRequestDetail(makeClient(transport), repo: "lumen/harbor", number: 7))
    #expect(detail.files.map(\.path) == ["a.ts", "b.ts", "c.ts"])
    #expect(transport.requests.count == 2)
    let second = try JSON(data: try #require(transport.requests.last?.httpBody))
    #expect(second["variables"]["after"].string == "c1" && second["variables"]["number"].int == 7)
    #expect(second["query"].string?.contains("statusCheckRollup") == false, "the later pages do not repeat the checks")
  }

  @Test func readingStopsAtTheLastPageAllowed() async throws {
    let transport = StubTransport { _, call in
      json(call == 1 ? detailWith(files: page(["p1.ts"], next: "c1")) : moreWith(files: page(["p\(call).ts"], next: "c\(call)")))
    }
    let detail = try #require(try await fetchPullRequestDetail(makeClient(transport), repo: "a/b", number: 7))
    #expect(transport.requests.count == maxFilePages && detail.files.count == maxFilePages)
  }

  @Test func aLaterPageThatFailsKeepsWhatWasRead() async throws {
    let transport = StubTransport { _, call in call == 1 ? json(detailWith(files: page(["a.ts"], next: "c1"))) : json("{}", status: 500) }
    let detail = try await fetchPullRequestDetail(makeClient(transport), repo: "a/b", number: 7)
    #expect(detail?.files.map(\.path) == ["a.ts"])
  }
}
