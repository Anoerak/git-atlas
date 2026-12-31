import Foundation
import Testing
@testable import GitAtlasKit

private func jsonQuery(_ q: SearchQuery) -> [String: Any] {
  var scope: [String: Any] = ["remotes": q.scope.remotes, "tags": q.scope.tags, "stashes": q.scope.stashes, "firstParent": q.scope.firstParent]
  if case .only(let names) = q.scope.branches { scope["branches"] = names } else { scope["branches"] = "all" }
  return ["text": q.text, "mode": q.mode.rawValue, "matchCase": q.matchCase, "regex": q.regex, "author": q.author as Any? ?? NSNull(), "range": q.range.rawValue,
          "path": q.path as Any? ?? NSNull(), "scope": scope]
}

private let queries: [SearchQuery] = [
  SearchQuery(text: "fix"),
  SearchQuery(text: "Fix the (bug)", mode: .message, matchCase: true, regex: true),
  SearchQuery(text: "ada", mode: .author),
  SearchQuery(text: "a.b*c", mode: .content),
  SearchQuery(text: "a.b*c", mode: .content, matchCase: true),
  SearchQuery(text: "a.b+c", mode: .content, matchCase: true, regex: true),
  SearchQuery(text: "src/[a]?.ts", mode: .file),
  SearchQuery(text: "src/[a]?.ts", mode: .file, matchCase: true),
  SearchQuery(text: "login", mode: .message, author: "grace", range: .month, path: "src/auth"),
  SearchQuery(text: "login", mode: .author, author: "ignored", range: .year),
  SearchQuery(text: "x", scope: GraphFilter(branches: .only(["main", "feature/x"]), remotes: false, tags: false)),
  SearchQuery(text: "x", scope: GraphFilter(remotes: false, tags: true)),
]

@Suite("Search: git arguments match the extension", .callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension"))
struct SearchArgsParityTests {
  @Test func searchArguments() throws {
    for q in queries {
      let theirs = try #require(extensionCall("core/git/search-args.ts", "buildSearchArgs", [jsonQuery(q), searchLimit]) as? [String])
      #expect(buildSearchArgs(q, limit: searchLimit) == theirs, "\(q)")
    }
  }

  @Test func matchArguments() throws {
    let hashes = ["aaa111", "bbb222"]
    for q in queries {
      let theirs = try #require(extensionCall("core/git/search-args.ts", "buildMatchArgs", [jsonQuery(q), hashes]) as? [String])
      #expect(buildMatchArgs(q, hashes: hashes) == theirs, "\(q)")
    }
  }

  @Test func highlightRanges() throws {
    let samples = ["Fix the (bug) in login", "Fix the Bug", "nothing here", "aaa.b*c and A.B*C"]
    for q in queries where q.text != "" {
      for text in samples {
        let theirs = try #require(extensionCall("core/format/highlight.ts", "matchRanges", [text, ["text": q.text, "regex": q.regex, "matchCase": q.matchCase, "mode": q.mode.rawValue]]) as? [[Int]])
        let mine = matchRanges(in: text, query: q).map { [text.utf16.distance(from: text.startIndex, to: $0.lowerBound), text.utf16.distance(from: text.startIndex, to: $0.upperBound)] }
        #expect(mine == theirs, "\(q.text) in \(text)")
      }
    }
  }
}

private func history() async throws -> FixtureRepo {
  let r = try await FixtureRepo()
  try await r.commit("start the project", file: "readme.md", text: "hello\n")
  try await r.commit("Fix the login bug", file: "src/auth/login.ts", text: "const token = 1\n")
  try r.write("src/auth/login.ts", "const token = 2\nconst Secret = 3\n")
  try await r.sh("add", "-A")
  try await r.sh("commit", "-q", "-m", "Rotate keys", "-m", "Long explanation: the secret rotates daily.\nSecond line.")
  try await r.sh("checkout", "-q", "-b", "side")
  let grace = ["GIT_AUTHOR_NAME": "Grace Hopper", "GIT_AUTHOR_EMAIL": "grace@example.com", "GIT_AUTHOR_DATE": "1700001000 +0000", "GIT_COMMITTER_DATE": "1700001000 +0000"]
  _ = try await r.git.run(["commit", "-q", "--allow-empty", "-m", "grace empty change"], env: grace)
  try await r.sh("checkout", "-q", "main")
  try await r.commit("Add docs", file: "docs/guide.md", text: "guide\n")
  return r
}

@Suite("Search: reading the whole history")
struct SearchReadTests {
  @Test func messageSearchIsCaseBlindByDefaultAndFindsBodies() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "login BUG")).hits.map(\.subject) == ["Fix the login bug"])
    #expect(await readSearch(r.git, query: SearchQuery(text: "bug login")).hits.isEmpty)
    let one = await readSearch(r.git, query: SearchQuery(text: "LOGIN"))
    #expect(one.hits.map(\.subject) == ["Fix the login bug"])
    let body = await readSearch(r.git, query: SearchQuery(text: "rotates daily"))
    #expect(body.hits.map(\.subject) == ["Rotate keys"])
    #expect(body.hits.first?.snippet == "Long explanation: the secret rotates daily.")
    #expect(one.hits.first?.snippet == nil)
    #expect(one.scanned == 5)
    #expect(!one.truncated)
  }

  @Test func matchCaseNarrows() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "fix the", matchCase: true)).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "Fix the", matchCase: true)).hits.count == 1)
  }

  @Test func regexAndItsErrors() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "^(Fix|Add) ", regex: true)).hits.map(\.subject) == ["Add docs", "Fix the login bug"])
    let bad = await readSearch(r.git, query: SearchQuery(text: "(unclosed", regex: true))
    #expect(bad.hits.isEmpty)
    #expect(bad.error?.contains("fatal") == false)
    #expect(bad.error?.isEmpty == false)
  }

  @Test func authorSearchAndTheAuthorFilter() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "grace", mode: .author)).hits.map(\.subject) == ["grace empty change"])
    #expect(await readSearch(r.git, query: SearchQuery(text: "login", author: "grace")).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "login", author: "ada")).hits.count == 1)
    // The author filter is ignored by an author search, which uses its own text.
    #expect(await readSearch(r.git, query: SearchQuery(text: "grace", mode: .author, author: "nobody")).hits.count == 1)
  }

  @Test func contentSearchShowsTheLineAndFile() async throws {
    let r = try await history()
    let hit = try #require(await readSearch(r.git, query: SearchQuery(text: "secret", mode: .content)).hits.first)
    #expect(hit.subject == "Rotate keys")
    #expect(hit.matches == [SearchMatch(path: "src/auth/login.ts", line: "+const Secret = 3")])
    #expect(await readSearch(r.git, query: SearchQuery(text: "secret", mode: .content, matchCase: true)).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "token = [12]", mode: .content, regex: true)).hits.count == 2)
  }

  @Test func fileSearchListsTheFiles() async throws {
    let r = try await history()
    let hits = await readSearch(r.git, query: SearchQuery(text: "auth", mode: .file)).hits
    #expect(hits.map(\.subject) == ["Rotate keys", "Fix the login bug"])
    #expect(hits.allSatisfy { $0.matches == [SearchMatch(path: "src/auth/login.ts", line: nil)] })
    #expect(await readSearch(r.git, query: SearchQuery(text: "AUTH", mode: .file, matchCase: true)).hits.isEmpty)
  }

  @Test func pathFilterAndScope() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "Add", path: "docs")).hits.map(\.subject) == ["Add docs"])
    // Only main: the commit on side is out of scope; every branch: it is in.
    let onlyMain = SearchQuery(text: "grace", scope: GraphFilter(branches: .only(["main"])))
    #expect(await readSearch(r.git, query: onlyMain).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "grace")).hits.count == 1)
  }

  @Test func theDateRangeUsesGitsRelativeDates() async throws {
    let r = try await history()
    // The fixture's commits are from November 2023.
    #expect(await readSearch(r.git, query: SearchQuery(text: "login", range: .week)).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "login", range: .any)).hits.count == 1)
  }

  @Test func hashPrefixNeedsFourHexDigitsAndAReachableCommit() async throws {
    let r = try await history()
    let full = try await r.rev("HEAD~1")
    #expect(await readSearch(r.git, query: SearchQuery(text: String(full.prefix(8)), mode: .hash)).hits.map(\.hash) == [full])
    #expect(await readSearch(r.git, query: SearchQuery(text: String(full.prefix(3)), mode: .hash)).hits.isEmpty)
    #expect(await readSearch(r.git, query: SearchQuery(text: "zzzz", mode: .hash)).hits.isEmpty)
    // A commit nothing points to any more is not offered.
    try await r.sh("checkout", "-q", "--detach", "HEAD")
    try await r.commit("lost", file: "lost.txt", text: "x\n")
    let lost = try await r.head()
    try await r.sh("checkout", "-q", "main")
    #expect(await readSearch(r.git, query: SearchQuery(text: String(lost.prefix(8)), mode: .hash)).hits.isEmpty)
  }

  @Test func anEmptyQueryFindsNothingAndTruncationIsReported() async throws {
    let r = try await history()
    #expect(await readSearch(r.git, query: SearchQuery(text: "  ")) == SearchResult())
    // One fast-import instead of 203 commit processes.
    var stream = ""
    for i in 0..<(searchLimit + 3) {
      let message = "bulk \(i)"
      stream += "commit refs/heads/main\ncommitter Ada Lovelace <ada@example.com> \(1_700_100_000 + i) +0000\ndata \(message.utf8.count)\n\(message)\n"
      if i == 0 { stream += "from refs/heads/main^0\n" }
      stream += "\n"
    }
    _ = try await r.git.run(["fast-import", "--quiet"], stdin: stream)
    try await r.sh("reset", "-q", "--hard")
    let result = await readSearch(r.git, query: SearchQuery(text: "bulk"))
    #expect(result.hits.count == searchLimit)
    #expect(result.truncated)
    #expect(describeSearchFoot(result).contains("or more"))
    #expect(describeSearch(result, loaded: 50, loading: false).hasPrefix("The newest 200 matches"))
  }

  @Test func describingTheResult() {
    #expect(describeSearch(nil, loaded: 0, loading: true) == "Searching the whole history...")
    #expect(describeSearch(nil, loaded: 0, loading: false) == "")
    #expect(describeSearch(SearchResult(scanned: 1234), loaded: 50, loading: false) == "No commits match in the whole history of 1,234 commits.")
    #expect(describeSearchFoot(SearchResult()) == "")
  }
}
