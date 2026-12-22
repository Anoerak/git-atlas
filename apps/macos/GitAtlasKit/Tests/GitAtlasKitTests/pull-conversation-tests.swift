import Foundation
import Testing
@testable import GitAtlasKit

private let conversationJSON = #"""
{"number":421,"title":"Add <b>a</b> limiter","url":"https://github.com/a/b/pull/421","state":"OPEN","isDraft":false,"createdAt":"2026-12-16T07:00:00Z",
 "mergedAt":null,"closedAt":null,"headRefName":"feature/limiter","baseRefName":"main","mergeStateStatus":"BEHIND","bodyHTML":"<p>Adds a limiter.</p><pre><code>x</code></pre>",
 "author":{"login":"mira","avatarUrl":"https://avatars.githubusercontent.com/u/1"},"mergedBy":null,"commits":{"totalCount":9},
 "labels":{"nodes":[{"name":"backend","color":"1d76db"},{"name":"odd","color":"zzz"}]},"assignees":{"nodes":[{"login":"priya-n"}]},
 "comments":{"totalCount":3,"nodes":[
   {"id":"c1","bodyHTML":"<p>Looks <em>good</em></p>","createdAt":"2026-12-16T08:00:00Z","url":"https://github.com/a/b/pull/421#c1","authorAssociation":"MEMBER","author":{"login":"devon-t","avatarUrl":"https://avatars.githubusercontent.com/u/2"}},
   {"id":"c2","bodyHTML":"<p>Thanks</p>","createdAt":"2026-12-16T06:00:00Z","url":"","authorAssociation":"NONE","author":null}]},
 "reviews":{"totalCount":2,"nodes":[
   {"id":"r1","state":"CHANGES_REQUESTED","bodyHTML":"<p>Please add tests</p>","submittedAt":"2026-12-16T08:30:00Z","url":"","author":{"login":"priya-n","avatarUrl":""}},
   {"id":"r2","state":"APPROVED","bodyHTML":"","submittedAt":"2026-12-16T08:45:00Z","url":"","author":{"login":"devon-t","avatarUrl":""}}]},
 "reviewThreads":{"totalCount":2,"nodes":[{"id":"t1","isResolved":true,"isOutdated":false,"path":"src/limiter.ts","line":42,
   "comments":{"nodes":[{"id":"tc1","bodyHTML":"<p>Why 42?</p>","createdAt":"2026-12-16T08:10:00Z","url":"","diffHunk":"@@ -1,2 +1,3 @@\n a\n-b\n+c","authorAssociation":"MEMBER","author":{"login":"priya-n","avatarUrl":""}}]}}]}}
"""#

private func conversation() throws -> PullConversation {
  try #require(mapPullConversation(try JSON(data: Data(conversationJSON.utf8)), repo: "a/b"))
}

private func page(_ conversation: PullConversation, dark: Bool = true) -> String {
  pullPageHTML(PullPageInput(conversation: conversation, checks: [], reviewDecision: .changesRequested, mergeable: .mergeable, dark: dark) { "AGO(\($0))" })
}

@Suite struct PullConversationTests {
  @Test func theConversationReadsTheDescriptionCommentsReviewsAndThreads() throws {
    let c = try conversation()
    #expect(c.state == .open && c.commitCount == 9 && c.mergeStatus == "BEHIND" && c.branch == "feature/limiter" && c.base == "main")
    #expect(c.descriptionHTML.hasPrefix("<p>Adds a limiter.</p>"))
    #expect(c.assignees == ["priya-n"])
    #expect(c.labels == [PullLabel(name: "backend", color: "1d76db"), PullLabel(name: "odd", color: "")], "a colour that is not six hex digits is dropped")
    #expect(c.comments.map(\.author) == ["devon-t", "ghost"], "a deleted account is a ghost")
    #expect(c.comments[0].association == "Member" && c.comments[1].association == "")
    #expect(c.reviews.map(\.verdict) == [.changesRequested, .approved])
    #expect(c.threads.count == 1 && c.threads[0].isResolved && c.threads[0].line == 42 && c.threads[0].comments[0].diffHunk.contains("+c"))
    #expect(c.commentCount == 3 && c.reviewCount == 2 && c.threadCount == 2, "the totals say how many exist, not how many were read")
  }

  @Test func theQueryIsSentOnceWithTheNumberAndNothingElseIsNeeded() async throws {
    let body = #"{"data":{"repository":{"pullRequest":"# + conversationJSON + #"}}}"#
    let transport = StubTransport { _, _ in json(body) }
    let found = try await fetchPullConversation(makeClient(transport), repo: "a/b", number: 421)
    #expect(found?.number == 421)
    #expect(transport.requests.count == 1)
    let sent = String(decoding: transport.requests[0].httpBody ?? Data(), as: UTF8.self)
    #expect(sent.contains("bodyHTML") && sent.contains("reviewThreads") && sent.contains("\\\"number\\\"") == false)
  }

  @Test func aMissingPullRequestIsNil() async throws {
    let transport = StubTransport { _, _ in json(#"{"data":{"repository":{"pullRequest":null}}}"#) }
    #expect(try await fetchPullConversation(makeClient(transport), repo: "a/b", number: 1) == nil)
    #expect(try await fetchPullConversation(makeClient(transport), repo: "not-a-repo", number: 1) == nil)
  }
}

@Suite struct PullPageTests {
  @Test func everyValueIsEscapedAndOnlyGitHubsBodyHTMLIsInsertedAsIs() throws {
    var c = try conversation()
    c.title = "<script>alert(1)</script> & \"q\""
    c.author = "<img src=x onerror=y>"
    c.branch = "a\"><b>"
    let html = page(c)
    #expect(!html.contains("<script>alert"))
    #expect(html.contains("&lt;script&gt;alert(1)&lt;/script&gt; &amp; &quot;q&quot;"))
    #expect(!html.contains("<img src=x"))
    #expect(!html.contains("a\"><b>"))
    #expect(html.contains("<p>Adds a limiter.</p>") && html.contains("<p>Looks <em>good</em></p>"), "GitHub's own HTML is kept")
  }

  @Test func thePolicyAllowsNoScriptNoFrameAndNoForm() throws {
    let html = page(try conversation())
    #expect(html.contains("default-src 'none'"))
    #expect(html.contains("img-src https:"))
    #expect(!html.contains("script-src") && !html.contains("<script"), "no script source is allowed, so none runs")
  }

  @Test func theTimelineIsInTimeOrderAndTheThreadShowsItsLines() throws {
    let html = page(try conversation())
    let order = ["Adds a limiter", "Thanks", "Looks <em>good</em>", "Why 42?", "Please add tests"].compactMap { html.range(of: $0)?.lowerBound }
    #expect(order.count == 5)
    // Thanks 06:00, devon 08:00, thread 08:10, review 08:30 (the description comes first because it is the opening comment).
    #expect(order == order.sorted())
    #expect(html.contains("src/limiter.ts:42") && html.contains("Resolved") && html.contains("class=\"add\">+c"))
    #expect(html.contains("requested changes") && html.contains("approved these changes"))
  }

  @Test func theMergeBoxSaysWhyItCannotMergeYet() throws {
    var c = try conversation()
    let input = PullPageInput(conversation: c, checks: [CheckItem(name: "a", status: .failed), CheckItem(name: "b", status: .passed)], reviewDecision: .changesRequested, mergeable: .conflicting, dark: false) { $0 }
    let html = pullPageHTML(input)
    #expect(html.contains("1 of 2 checks failed") && html.contains("Changes requested") && html.contains("conflicts that must be resolved"))
    c.state = .merged
    c.mergedBy = "devon-t"
    c.mergedAt = "2026-12-17T00:00:00Z"
    let merged = pullPageHTML(PullPageInput(conversation: c, checks: [], reviewDecision: .none, mergeable: .unknown, dark: false) { $0 })
    #expect(merged.contains("Merged") && merged.contains("by devon-t") && !merged.contains("conflicts that must"))
  }

  @Test func anEmptyDescriptionAndHiddenItemsAreSaid() throws {
    var c = try conversation()
    c.descriptionHTML = ""
    c.commentCount = 90
    let html = page(c)
    #expect(html.contains("No description provided."))
    #expect(html.contains("more items are on GitHub"))
  }
}

@Suite struct PullFilePatchTests {
  private let filesJSON = #"""
  [{"filename":"src/a.ts","status":"modified","additions":1,"deletions":1,"patch":"@@ -1,2 +1,2 @@ fn\n keep\n-old\n+new"},
   {"filename":"src/b.ts","previous_filename":"src/old-b.ts","status":"renamed","additions":0,"deletions":0},
   {"filename":"img.png","status":"added","additions":0,"deletions":0},
   {"filename":"big.json","status":"modified","additions":9000,"deletions":10}]
  """#

  @Test func aPatchBecomesTheDiffThePanelShows() throws {
    let files = mapPullFilePatches(try JSON(data: Data(filesJSON.utf8)))
    #expect(files.map(\.path) == ["src/a.ts", "src/b.ts", "img.png", "big.json"])
    #expect(files.map(\.status) == [.M, .R, .A, .M])
    #expect(files[1].oldPath == "src/old-b.ts")
    let diff = files[0].diff
    #expect(diff.hunks.count == 1 && diff.additions == 1 && diff.deletions == 1)
    #expect(diff.hunks[0].lines.map(\.kind) == [.context, .removed, .added])
    #expect(diff.hunks[0].lines[1].oldNumber == 2 && diff.hunks[0].lines[2].newNumber == 2)
  }

  @Test func aFileWithoutAPatchSaysWhy() throws {
    let files = mapPullFilePatches(try JSON(data: Data(filesJSON.utf8)))
    #expect(files[2].diff.hunks.isEmpty && files[2].diff.note?.contains("binary") == true)
    #expect(files[3].diff.hunks.isEmpty && files[3].diff.note?.contains("too large") == true)
  }

  @Test func theFilesAreReadPageByPageUpToTheCap() async throws {
    let transport = StubTransport { request, _ in
      let page = Int(URLComponents(url: request.url!, resolvingAgainstBaseURL: false)?.queryItems?.first { $0.name == "page" }?.value ?? "1") ?? 1
      let link = #"<https://api.github.com/repos/a/b/pulls/1/files?per_page=100&page=\#(page + 1)>; rel="next""#
      return json(#"[{"filename":"f\#(page).ts","status":"added","additions":1,"deletions":0,"patch":"@@ -0,0 +1 @@\n+x"}]"#, headers: ["link": link])
    }
    let files = try await fetchPullFilePatches(makeClient(transport), repo: "a/b", number: 1)
    #expect(files.map(\.path) == ["f1.ts", "f2.ts", "f3.ts", "f4.ts", "f5.ts"], "five pages at most")
    #expect(transport.requests.count == 5)
    #expect(transport.requests[0].url?.absoluteString.contains("/repos/a/b/pulls/1/files?per_page=100") == true)
  }
}
