import Foundation
import Testing
@testable import GitAtlasKit

@Suite struct PullStartTests {
  @Test func theRemoteIsTheTrackedOneThenOriginThenTheFirstOnTheHost() {
    let all = [("fork", "git@github.com:me/app.git"), ("origin", "https://github.com/acme/app"), ("backup", "https://gitlab.com/acme/app"), ("path", "/srv/git/app.git")]
      .map { (name: $0.0, url: $0.1) }
    #expect(targetRemote(all, tracked: "fork", host: "github.com")?.repo.slug == "me/app")
    #expect(targetRemote(all, tracked: nil, host: "github.com")?.repo.slug == "acme/app")
    #expect(targetRemote(all, tracked: "backup", host: "GitHub.com")?.name == "origin")
    #expect(targetRemote(all, tracked: nil, host: "example.org") == nil)
    #expect(targetRemote([], tracked: nil, host: "github.com") == nil)
  }

  @Test func theHeadIsNamedAsTheRemoteKnowsIt() {
    #expect(headOnRemote("local", upstream: "origin/other", remote: "origin") == "other")
    #expect(headOnRemote("local", upstream: nil, remote: "origin") == "local")
    #expect(headOnRemote("local", upstream: "fork/other", remote: "origin") == "local")
    #expect(headOnRemote("local", upstream: "originx/other", remote: "origin") == "local")
    #expect(headOnRemote("local", upstream: "origin/", remote: "origin") == "local")
  }

  @Test func theDefaultBaseComesFirstAndTheBranchItselfNever() {
    let found = ["release/1", "main", "feature/x", "HEAD", "dev", "dev", ""]
    #expect(baseChoices(defaultBranch: "main", remoteBranches: found, head: "feature/x") == ["main", "dev", "release/1"])
    #expect(baseChoices(defaultBranch: "feature/x", remoteBranches: found, head: "feature/x") == ["dev", "main", "release/1"])
    #expect(baseChoices(defaultBranch: "", remoteBranches: [], head: "x").isEmpty)
  }

  @Test func theTitleAndDescriptionStartFromTheCommitTheBranchNameOrTheTemplate() {
    #expect(defaultPullTitle(branch: "feature/rate-limiter", subject: "  Add the limiter ", commits: 1) == "Add the limiter")
    #expect(defaultPullTitle(branch: "feature/rate-limiter", subject: "Add the limiter", commits: 3) == "Rate limiter")
    #expect(defaultPullTitle(branch: "fix_login_loop", subject: "", commits: 1) == "Fix login loop")
    #expect(defaultPullTitle(branch: "", subject: "", commits: 2) == "")
    #expect(defaultPullBody(template: "## What\n\n## Why\n\n\n", commitBody: "body", commits: 1) == "## What\n\n## Why\n")
    #expect(defaultPullBody(template: "  \n", commitBody: " body ", commits: 1) == "body")
    #expect(defaultPullBody(template: nil, commitBody: "body", commits: 2) == "")
  }

  @Test func namesAreSplitOnceEachAndRefusalsAreSaidInOneBreath() {
    #expect(typedNames("bug, @mira-k bug\n docs ,") == ["bug", "mira-k", "docs"])
    #expect(typedNames(" , \n").isEmpty)
    #expect(partialNote([]) == nil)
    #expect(partialNote([("labels", "No."), ("assignees", "No."), ("milestone", "No.")]) == "The labels, assignees and milestone could not be set: No.")
    #expect(partialNote([("labels", "A."), ("milestone", "B.")]) == "The labels could not be set: A. The milestone could not be set: B.")
  }

  private func branchRepo() async throws -> FixtureRepo {
    let repo = try await FixtureRepo()
    try await repo.commit("first")
    try await repo.sh("remote", "add", "origin", "https://github.com/acme/app.git")
    try await repo.sh("update-ref", "refs/remotes/origin/main", "HEAD")
    try await repo.sh("switch", "-q", "-c", "feature/limits")
    return repo
  }

  @Test func theFactsOfABranchComeFromTheRepository() async throws {
    let repo = try await branchRepo()
    try repo.write("limit.txt", "one\n")
    try await repo.sh("add", "-A")
    try await repo.sh("commit", "-q", "-m", "Add a limit", "-m", "Because of the queue.")
    var facts = try await readPullStartFacts(repo.git, root: repo.path, branch: "feature/limits", host: "github.com")
    #expect(facts.repo == "acme/app" && facts.head == "feature/limits" && !facts.pushed)
    #expect(facts.subject == "Add a limit" && facts.body == "Because of the queue." && facts.template == nil)
    try await repo.sh("update-ref", "refs/remotes/origin/feature/limits", "HEAD")
    facts = try await readPullStartFacts(repo.git, root: repo.path, branch: "feature/limits", host: "github.com")
    #expect(facts.pushed && facts.unpushed == 0 && facts.remoteBranches.sorted() == ["feature/limits", "main"])
    try await repo.commit("one more")
    #expect(try await readPullStartFacts(repo.git, root: repo.path, branch: "feature/limits", host: "github.com").unpushed == 1)
    try await repo.sh("update-ref", "refs/remotes/origin/feature/limits", "HEAD")
    #expect(await commitsAhead(repo.git, remote: "origin", base: "main", branch: "feature/limits") == 2)
    #expect(await commitsAhead(repo.git, remote: "origin", base: "never-fetched", branch: "feature/limits") == 2)
    await #expect(throws: PullStartRefused.self) { try await readPullStartFacts(repo.git, root: repo.path, branch: "--all", host: "github.com") }
    await #expect(throws: PullStartRefused.self) { try await readPullStartFacts(repo.git, root: repo.path, branch: "main", host: "example.org") }
  }

  @Test func aTemplateIsReadOnlyFromAPlainFileInsideTheRepository() async throws {
    let repo = try await branchRepo()
    let outside = (repo.root as NSString).appendingPathComponent("outside")
    try repo.write("pull_request_template.md", "private\n", in: outside)
    let files = FileManager.default
    // A link to a file outside.
    try files.createSymbolicLink(atPath: "\(repo.path)/pull_request_template.md", withDestinationPath: "\(outside)/pull_request_template.md")
    #expect(readPullTemplate(root: repo.path) == nil)
    // A folder that leads outside.
    try files.createSymbolicLink(atPath: "\(repo.path)/docs", withDestinationPath: outside)
    #expect(readPullTemplate(root: repo.path) == nil)
    try repo.write(".github/pull_request_template.md", String(repeating: "x", count: 65_537))
    #expect(readPullTemplate(root: repo.path) == nil)
    try repo.write(".github/pull_request_template.md", "## Why\n")
    #expect(readPullTemplate(root: repo.path) == "## Why\n")
  }

  @Test func aNewPullRequestIsSentOnceAndOddNamesNotAtAll() async throws {
    let transport = StubTransport { _, _ in json(#"{"number":12,"html_url":"https://github.com/acme/app/pull/12"}"#) }
    let new = NewPull(title: " Add a limit ", body: "Why", head: "feature/limits", base: "main", draft: true)
    let made = try await createPull(makeClient(transport), repo: "acme/app", new: new)
    #expect(made == CreatedPull(number: 12, url: "https://github.com/acme/app/pull/12"))
    let request = try #require(transport.requests.first)
    #expect(transport.requests.count == 1 && request.httpMethod == "POST" && request.url?.path == "/repos/acme/app/pulls")
    #expect(try JSON(data: try #require(request.httpBody)) == .object([
      "title": .string("Add a limit"), "body": .string("Why"), "head": .string("feature/limits"), "base": .string("main"), "draft": .bool(true)]))

    let none = StubTransport { _, _ in json("{}") }
    let client = makeClient(none)
    for (head, base) in [("-x", "main"), ("a..b", "main"), ("a b", "main"), ("main", "main"), ("", "main")] {
      await #expect(throws: GitHubError.self) { try await createPull(client, repo: "acme/app", new: NewPull(title: "t", body: "", head: head, base: base, draft: false)) }
    }
    await #expect(throws: GitHubError.self) { try await createPull(client, repo: "acme", new: new) }
    await #expect(throws: GitHubError.self) { try await addLabels(client, repo: "acme/app", number: 12, labels: []) }
    await #expect(throws: GitHubError.self) { try await addAssignees(client, repo: "acme/app", number: 12, logins: ["a\nb"]) }
    await #expect(throws: GitHubError.self) { try await setMilestone(client, repo: "acme/app", number: 12, milestone: 0) }
    #expect(none.requests.isEmpty)
  }

  @Test func whatGoesToCopilotLeavesOutSecretsAndLockFiles() async throws {
    let repo = try await branchRepo()
    try repo.write("limit.swift", "let limit = 3\n")
    try repo.write(".env", "TOKEN=do-not-send\n")
    try repo.write("package-lock.json", "{}\n")
    try await repo.sh("add", "-A")
    try await repo.sh("commit", "-q", "-m", "Add a limit")
    let request = PullTextRequest(remote: "origin", base: "main", branch: "feature/limits", template: "## Why",
                                  labels: [.init(name: "bug", color: "", description: "Broken")], milestones: [])
    let job = try await preparePullText(repo.git, request: request)
    #expect(job.prompt.contains("let limit = 3") && job.prompt.contains("- bug: Broken") && job.prompt.contains(".env (changes not shown)"))
    #expect(!job.prompt.contains("do-not-send"))
    #expect(job.consent.contains("between main and feature/limits") && job.consent.contains("2 files left out"))
    await #expect(throws: PullStartRefused.self) {
      try await preparePullText(repo.git, request: PullTextRequest(remote: "origin", base: "feature/limits", branch: "main", template: nil, labels: [], milestones: []))
    }
  }

  @Test func theReplyIsReadAndOnlyOfferedNamesAreKept() throws {
    let reply = "Here:\n```json\n{\"title\": \"  Add the\\nlimit \", \"body\": \"Why.\\r\\n- one\\n\", \"labels\": [\"FEATURE\", \"nope\", \"feature\"], \"milestone\": \"V2\"}\n```"
    let text = try parsePullText(reply, labels: ["bug", "Feature"], milestones: ["v2"])
    #expect(text == PullText(title: "Add the limit", body: "Why.\n- one", labels: ["Feature"], milestone: "v2"))
    for bad in ["", "Add the limit", "{not json}", "{\"body\": \"x\"}", "}{"] {
      #expect(throws: PullStartRefused.self) { try parsePullText(bad, labels: [], milestones: []) }
    }
  }
}
