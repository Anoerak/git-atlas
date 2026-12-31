import Testing
@testable import GitAtlasKit

@Suite struct InboxScopeTests {
  private func thread(_ repo: String, _ reason: String) -> GithubNotification {
    GithubNotification(id: "\(repo):\(reason)", unread: true, reason: reason, updatedAt: "2026-12-29T10:00:00Z", title: "t", subjectType: "Issue", repo: repo, webUrl: "https://github.com/x", number: 1)
  }

  @Test func aReasonOrAPlaceHidesAThreadAndAnOwnerIsNotAPrefix() {
    let scope = InboxScope(hiddenReasons: ["ci_activity"], hiddenPlaces: ["acme", "lumen/harbor"])
    #expect(scope.hides(thread("o/r", "ci_activity")))
    #expect(scope.hides(thread("Acme/app", "mention")))
    #expect(scope.hides(thread("lumen/Harbor", "mention")))
    #expect(!scope.hides(thread("lumen/other", "mention")))
    #expect(!scope.hides(thread("acme-labs/app", "mention")))
    #expect(scope.shown([thread("o/r", "ci_activity"), thread("acme/a", "mention"), thread("o/r", "mention")]).count == 1)
  }

  @Test func theNarrowCountKeepsOnlyWhatAsksSomething() {
    let items = ["review_requested", "mention", "assign", "team_mention", "comment", "ci_activity"].map { thread("o/r", $0) } + [thread("hidden/r", "review_requested")]
    var scope = InboxScope(hiddenPlaces: ["hidden"])
    #expect(scope.counted(items).count == 6)
    scope.countOwn = true
    #expect(scope.counted(items).count == 4)
    #expect(scope.shown(items).count == 6, "the list is not narrowed by the count")
  }

  @Test func aPlaceIsAnOwnerOrAnOwnerAndANameAndNothingElse() {
    #expect(inboxPlace(" Acme ") == "acme")
    #expect(inboxPlace("Acme/Harbor-API") == "acme/harbor-api")
    #expect(inboxPlace("https://github.com/Acme/app.git") == "acme/app")
    #expect(inboxPlace("acme/") == "acme")
    for odd in ["", " ", "a/b/c", "../x", "a b", "/a", ".hidden/x", "a\u{e9}", "a;b", "https://evil.example/a/b", String(repeating: "n", count: 101)] {
      #expect(inboxPlace(odd) == nil, "\(odd)")
    }
  }

  @Test func theModeDecidesWhatIsAskedFor() async throws {
    for (mode, query) in [(InboxMode.all, "all=true&is_done=false&per_page=50"), (.unread, "per_page=50"), (.participating, "all=true&is_done=false&participating=true&per_page=50")] {
      let transport = StubTransport { _, _ in json("[]") }
      _ = try await pollNotifications(makeClient(transport), mode: mode)
      #expect(transport.requests.first?.url?.query == query)
    }
  }
}
