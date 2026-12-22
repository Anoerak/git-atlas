import Foundation
import Testing
@testable import GitAtlasKit

private func pr(_ number: Int, repo: String = "o/harbor-api", branch: String = "feature/x", author: String = "devon", checks: ChecksState = .success, review: ReviewState = .none, counts: CheckCounts? = nil) -> PullRequest {
  PullRequest(
    number: number, title: "Title \(number)", url: "https://github.com/\(repo)/pull/\(number)", repo: repo, isDraft: false,
    createdAt: "2026-12-15T10:00:00Z", updatedAt: "2026-12-15T11:00:00Z", author: author, authorIsBot: false, branch: branch,
    isCrossRepository: false, labels: [], mergeable: .mergeable, checks: checks, checkCounts: counts, review: review, hasPendingReviewRequests: false)
}

private func thread(_ id: String, reason: String, unread: Bool = true, at: String = "2026-12-15T11:00:00Z") -> GithubNotification {
  GithubNotification(id: id, unread: unread, reason: reason, updatedAt: at, title: "Thread \(id)", subjectType: "PullRequest", repo: "o/harbor-api", webUrl: "https://github.com/o/harbor-api/pull/1", number: 1)
}

private let now = parseTimestamp("2026-12-16T00:00:00Z")!

@Suite struct SnapshotTests {
  @Test func signedOutIsEmptyButKeepsTheRepositories() {
    let snapshot = makeSnapshot(signedIn: false, login: nil, sections: nil, inbox: [], repos: [SnapshotRepoInput(name: "r", path: "/r", graph: nil, status: nil)], details: [:], now: now)
    #expect(!snapshot.signedIn && snapshot.pulls.isEmpty && snapshot.needs.total == 0)
    #expect(snapshot.repos.map(\.name) == ["r"] && snapshot.generatedAt == now)
  }

  @Test func theNumbersAndRowsComeFromTheSectionsAndTheInbox() {
    let sections = groupPullRequests(
      mine: [pr(421, checks: .pending, counts: CheckCounts(passed: 2, failed: 0, pending: 3)), pr(88, repo: "o/pixel-forge", checks: .failure, review: .changesRequested)],
      review: [pr(231, repo: "o/copper-ui"), pr(229, repo: "o/copper-ui")], staleDays: 30, ignoreBots: false, now: now)
    let inbox = [thread("1", reason: "review_requested"), thread("2", reason: "ci_activity", at: "2026-12-15T12:00:00Z"), thread("3", reason: "mention", unread: false)]
    let details = ["o/harbor-api#421": PullRequestDetail(
      number: 421, repo: "o/harbor-api", title: "t", url: "u", state: .open, isDraft: false, author: "a", createdAt: "x", branch: "b", base: "main", additions: 0, deletions: 0,
      changedFiles: 0, reviewDecision: .none, mergeable: .mergeable, requestedReviewers: [], checks: [CheckItem(name: "build", status: .passed, startedAt: nil, completedAt: nil)])]
    let snapshot = makeSnapshot(signedIn: true, login: "mira", sections: sections, inbox: inbox, repos: [], details: details, now: now)
    #expect(snapshot.needs.reviews == 2 && snapshot.needs.failing == 1 && snapshot.needs.changesRequested == 1)
    #expect(snapshot.pulls.prefix(2).allSatisfy { $0.section == "review" } && snapshot.pulls.contains { $0.number == 421 && $0.section == "mine" })
    #expect(snapshot.inbox == InboxSummary(unread: 2, reviewRequested: 1, ciFailures: 1))
    #expect(snapshot.threads.map(\.id) == ["2", "1"])
    #expect(snapshot.checks.count == 1 && snapshot.checks[0].number == 421 && snapshot.checks[0].rows.map(\.name) == ["build"])
  }

  @Test func theListsAreCapped() {
    let many = (1...20).map { pr($0) }
    let inbox = (1...20).map { thread(String($0), reason: "mention") }
    let snapshot = makeSnapshot(signedIn: true, login: "m", sections: groupPullRequests(mine: [], review: many, staleDays: 30, ignoreBots: false, now: now), inbox: inbox, repos: [], details: [:], now: now)
    #expect(snapshot.pulls.count == 8 && snapshot.threads.count == 6)
  }

  @Test func aRepositoryCarriesItsBranchRowsAndLinkedPullRequest() async throws {
    let repo = try await Scenario.busy()
    let graph = try await readGraph(repo.git, filter: GraphFilter(), limit: 50)
    let status = try await readStatus(repo.git)
    let name = (repo.path as NSString).lastPathComponent
    let sections = groupPullRequests(mine: [pr(7, repo: "o/\(name)", branch: status.branch ?? "main", checks: .pending, counts: CheckCounts(passed: 1, failed: 0, pending: 1))], review: [], staleDays: 30, ignoreBots: false, now: now)
    let snapshot = makeSnapshot(signedIn: true, login: "m", sections: sections, inbox: [], repos: [SnapshotRepoInput(name: name, path: repo.path, graph: graph, status: status)], details: [:], now: now)
    let entry = try #require(snapshot.repos.first)
    #expect(entry.branch == status.branch && entry.rows.count <= 8 && !entry.rows.isEmpty && entry.prNumber == 7 && entry.prChecks?.pending == 1)
    #expect(entry.changes == status.staged.count + status.changed.count + status.untracked.count + status.conflicted.count)
  }

  @Test func aStoppedRebaseKeepsItsBranchAndConflicts() async throws {
    let repo = try await Scenario.conflict(.rebase)
    let status = try await readStatus(repo.git)
    let entry = makeSnapshot(signedIn: false, login: nil, sections: nil, inbox: [], repos: [SnapshotRepoInput(name: "r", path: repo.path, graph: nil, status: status)], details: [:], now: now).repos[0]
    #expect(entry.operation == .rebase && entry.branch == "other" && entry.conflicts == ["c.txt"] && entry.step != nil)
  }

  @Test func theFileSurvivesARoundTripAndRefusesAnotherVersion() throws {
    var snapshot = makeSnapshot(signedIn: true, login: "m", sections: nil, inbox: [], repos: [], details: [:], now: now)
    snapshot.needs.total = 5
    let data = try encodeSnapshot(snapshot)
    #expect(decodeSnapshot(data) == snapshot)
    snapshot.version = 99
    #expect(decodeSnapshot(try encodeSnapshot(snapshot)) == nil)
    #expect(decodeSnapshot(Data("not json".utf8)) == nil)
  }
}

@Suite struct FetchActionTests {
  @Test func fetchAllBringsInWhatAnotherCloneAdded() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("first")
    let remote = (repo.root as NSString).appendingPathComponent("origin.git")
    try await repo.sh("init", "-q", "--bare", "-b", "main", remote)
    try await repo.sh("remote", "add", "origin", remote)
    try await repo.sh("push", "-q", "-u", "origin", "main")
    // Another clone pushes a commit and a branch.
    let other = (repo.root as NSString).appendingPathComponent("other")
    try await repo.sh("clone", "-q", remote, other)
    try await repo.commit("second", in: other)
    try await repo.sh("push", "-q", "origin", "main", in: other)
    try await repo.sh("push", "-q", "origin", "main:extra", in: other)
    let before = try await repo.sh("rev-parse", "origin/main").trimmingCharacters(in: .whitespacesAndNewlines)
    try await fetchAll(repo.git)
    let after = try await repo.sh("rev-parse", "origin/main").trimmingCharacters(in: .whitespacesAndNewlines)
    #expect(before != after)
    #expect(try await repo.sh("branch", "-r").contains("origin/extra"))
    // The branch another clone deleted is pruned.
    try await repo.sh("push", "-q", "origin", "--delete", "extra", in: other)
    try await fetchAll(repo.git)
    #expect(try await !repo.sh("branch", "-r").contains("origin/extra"))
  }
}

@Suite struct QuietStateTests {
  private func tempURL() -> URL { FileManager.default.temporaryDirectory.appendingPathComponent("quiet-\(UUID().uuidString).json") }

  @Test func quietUntilItsTimeThenNot() {
    let now = Date()
    #expect(QuietState(until: now.addingTimeInterval(60)).isQuiet(at: now))
    #expect(!QuietState(until: now.addingTimeInterval(-1)).isQuiet(at: now))
    #expect(!QuietState(until: nil).isQuiet(at: now))
  }

  @Test func theFileRoundTripsAndAMissingOrDamagedOneIsNotQuiet() throws {
    let url = tempURL()
    defer { try? FileManager.default.removeItem(at: url) }
    #expect(QuietState.read(at: url) == QuietState(until: nil))
    let until = Date(timeIntervalSince1970: 1_800_000_000)
    QuietState(until: until).write(to: url)
    #expect(QuietState.read(at: url).until == until)
    try Data("garbage".utf8).write(to: url)
    #expect(QuietState.read(at: url) == QuietState(until: nil))
    QuietState(until: nil).write(to: nil)
    #expect(QuietState.read(at: nil) == QuietState(until: nil))
  }
}
