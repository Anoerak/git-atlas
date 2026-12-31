import Foundation
import Testing
@testable import GitAtlasKit

private func status(operation: OperationKind? = nil, conflicted: [String] = [], rebase: RebaseProgress? = nil, branch: String? = "feature/x") -> StatusData {
  StatusData(
    branch: branch, upstream: nil, ahead: 0, behind: 0, headHash: nil, operation: operation, rebase: rebase, fetchedAt: nil,
    staged: [], changed: [], untracked: [], conflicted: conflicted.map { FileChange(path: $0, oldPath: nil, status: .U, additions: nil, deletions: nil) })
}

private func pull(_ number: Int, checks: ChecksState = .success, counts: CheckCounts? = nil, draft: Bool = false) -> PullRequest {
  PullRequest(
    number: number, title: "Title \(number)", url: "https://github.com/o/r/pull/\(number)", repo: "o/r", isDraft: draft,
    createdAt: "2026-12-15T10:00:00Z", updatedAt: "2026-12-15T10:00:00Z", author: "devon", authorIsBot: false, branch: "b\(number)",
    isCrossRepository: false, labels: [], mergeable: .mergeable, checks: checks, checkCounts: counts, review: .none, hasPendingReviewRequests: false)
}

@Suite struct ActivityDerivationTests {
  @Test func elapsedTimeReadsEveryFormatPsPrints() {
    #expect(parseElapsed("00:05") == 5)
    #expect(parseElapsed("1:02") == 62)
    #expect(parseElapsed("01:02:03") == 3723)
    #expect(parseElapsed("2-03:04:05") == 2 * 86400 + 3 * 3600 + 4 * 60 + 5)
    #expect(parseElapsed("x") == nil)
  }

  // The words under the resting notch, composed as the Linux bar does.
  @Test func theRestingLineIsTheTitleAndTheDetail() throws {
    var item = try #require(operationActivity(repoName: "harbor", repoPath: "/h", status: status(operation: .merge, conflicted: ["a"])))
    #expect(item.restLine == "\(item.title) · \(item.subtitle)" && !item.subtitle.isEmpty)
    item.subtitle = ""
    #expect(item.restLine == item.title)
  }

  @Test func onlyGitPushCountsAsAPush() {
    let output = """
      101 00:07 /usr/bin/git push origin feature/rate-limiter
      102 00:07 /usr/libexec/git-core/git-remote-https origin https://example.invalid/o/r.git
      103 01:20 git -C /work/harbor-api push --force-with-lease origin HEAD:refs/heads/topic
      104 00:03 /usr/bin/git pull origin main
      105 00:02 /usr/bin/ssh git@example.invalid git-receive-pack o/r.git
      106 00:01 git -c core.editor=true push
      garbage line
      """
    let found = parsePushProcesses(output)
    #expect(found.map(\.pid) == [101, 103, 106])
    #expect(found[0] == PushProcess(pid: 101, seconds: 7, remote: "origin", branch: "feature/rate-limiter", directory: nil))
    #expect(found[1].directory == "/work/harbor-api" && found[1].remote == "origin" && found[1].branch == "refs/heads/topic")
    #expect(found[2].remote == nil && found[2].branch == nil)
  }

  @Test func aRebaseInConflictIsTheUrgentActivityUntilItIsFinished() {
    let rebase = RebaseProgress(step: 2, total: 4, branch: "feature/x", onto: "main", stoppedHash: "f05b48d", stoppedSubject: "Add bucket", reason: .conflict, autostash: false)
    let stopped = operationActivity(repoName: "harbor-api", repoPath: "/r", status: status(operation: .rebase, conflicted: ["a.ts", "b.ts"], rebase: rebase))
    #expect(stopped?.title == "Rebase stopped" && stopped?.count == "2" && stopped?.tint == .alert && stopped?.subtitle == "feature/x onto main")
    let resolved = operationActivity(repoName: "harbor-api", repoPath: "/r", status: status(operation: .rebase, conflicted: [], rebase: rebase))
    #expect(resolved?.title == "Rebase ready to continue" && resolved?.count == nil && resolved?.tint == .running)
    // A rebase has no current branch: the branch being rebased comes from the rebase state.
    let detached = operationActivity(repoName: "harbor-api", repoPath: "/r", status: status(operation: .rebase, conflicted: ["a.ts"], rebase: rebase, branch: nil))
    #expect(detached?.subtitle == "feature/x onto main")
    if case let .operation(body)? = detached?.body { #expect(body.branch == "feature/x") } else { Issue.record("not an operation body") }
    #expect(operationActivity(repoName: "harbor-api", repoPath: "/r", status: status()) == nil)
    #expect(operationActivity(repoName: "h", repoPath: "/r", status: status(operation: .merge, conflicted: ["a"]))?.title == "Merge stopped")
  }

  @Test func checksShowOnlyWhileTheyAreRunning() {
    #expect(checksActivity(pull(1, checks: .success), detail: nil) == nil)
    let running = checksActivity(pull(2, checks: .pending, counts: CheckCounts(passed: 2, failed: 0, pending: 3)), detail: nil)
    #expect(running?.title == "Checks running" && running?.count == "2/5" && running?.tint == .running)
    let failing = checksActivity(pull(3, checks: .pending, counts: CheckCounts(passed: 1, failed: 1, pending: 2)), detail: nil)
    #expect(failing?.title == "Checks failing" && failing?.tint == .alert && failing!.urgency > running!.urgency)
  }

  @Test func theCompactPairIsTheUrgentOneThenTheNext() {
    let operation = operationActivity(repoName: "r", repoPath: "/r", status: status(operation: .merge, conflicted: ["a"]))!
    let checks = checksActivity(pull(2, checks: .pending), detail: nil)!
    let review = reviewRequestedActivity(pull(3))
    let pair = compactPair([review, checks, operation])
    #expect(pair.left?.kind == .operation && pair.right?.kind == .checks)
    #expect(compactPair([]).left == nil)
  }
}

@Suite struct ActivityEventTests {
  @Test func theFirstLoadOnlyRemembers() {
    var tracker = PullTracker()
    let first = tracker.update(mine: [pull(1)], review: [pull(9)])
    #expect(first.events.isEmpty && first.gone.isEmpty)
  }

  @Test func aNewReviewRequestIsAnEventOnce() {
    var tracker = PullTracker()
    _ = tracker.update(mine: [], review: [pull(9)])
    let second = tracker.update(mine: [], review: [pull(9), pull(10)])
    #expect(second.events == [.reviewRequested(pull(10))])
    #expect(tracker.update(mine: [], review: [pull(9), pull(10)]).events.isEmpty)
  }

  @Test func checksTurningFailingIsAnEventOnce() {
    var tracker = PullTracker()
    _ = tracker.update(mine: [pull(1, checks: .pending)], review: [])
    #expect(tracker.update(mine: [pull(1, checks: .failure)], review: []).events == [.checksFailed(pull(1, checks: .failure))])
    #expect(tracker.update(mine: [pull(1, checks: .failure)], review: []).events.isEmpty)
  }

  @Test func aPullRequestThatLeftTheOpenListIsReportedForALookup() {
    var tracker = PullTracker()
    _ = tracker.update(mine: [pull(1), pull(2)], review: [])
    let result = tracker.update(mine: [pull(2)], review: [])
    #expect(result.gone.map(\.number) == [1] && result.events.isEmpty)
  }

  @Test func anOperationIsAnnouncedWhenItStopsAndNotWhenItWasThereAtLaunch() {
    var tracker = OperationTracker()
    #expect(tracker.update(repoName: "r", repoPath: "/r", status: status(operation: .rebase, conflicted: ["a"])) == nil)
    #expect(tracker.update(repoName: "r", repoPath: "/r", status: status()) == nil)
    let stopped = tracker.update(repoName: "r", repoPath: "/r", status: status(operation: .merge, conflicted: ["a", "b"]))
    #expect(stopped == .operationStopped(repoName: "r", repoPath: "/r", kind: .merge, files: 2, step: nil, total: nil, branch: "feature/x"))
    #expect(tracker.update(repoName: "r", repoPath: "/r", status: status(operation: .merge, conflicted: ["a"])) == nil)
    #expect(tracker.update(repoName: "other", repoPath: "/o", status: status(operation: .merge, conflicted: ["a"])) == nil)
  }

  @Test func aPushThatLeavesTheProcessListHasFinished() {
    var tracker = PushTracker()
    let push = PushProcess(pid: 7, seconds: 3, remote: "origin", branch: "x", directory: nil)
    #expect(tracker.update([push]).isEmpty)
    #expect(tracker.update([push]).isEmpty)
    #expect(tracker.update([]) == [push])
    #expect(tracker.update([]).isEmpty)
  }
}

@Suite struct NotificationPlanTests {
  @Test func aConflictIsTimeSensitiveWithOpenActionsOnly() {
    let plan = notificationPlan(for: .operationStopped(repoName: "harbor-api", repoPath: "/r", kind: .rebase, files: 2, step: 2, total: 4, branch: "feature/x"))
    #expect(plan.level == .timeSensitive && plan.thread == "harbor-api" && plan.surface == .changes)
    #expect(plan.title == "Rebase stopped on a conflict")
    #expect(plan.body == "feature/x in harbor-api. 2 files in conflict at step 2 of 4.")
    #expect(plan.actions.map(\.title) == ["Open in VS Code", "Show in graph"])
    #expect(!plan.actions.contains { $0.title.localizedCaseInsensitiveContains("abort") || $0.title.localizedCaseInsensitiveContains("merge") })
  }

  @Test func oneFileAndNoStepReadCleanly() {
    let plan = notificationPlan(for: .operationStopped(repoName: "r", repoPath: "/r", kind: .merge, files: 1, step: nil, total: nil, branch: nil))
    #expect(plan.body == "in r. 1 file in conflict.")
  }

  @Test func theOtherFourEventsHaveTheirLevelsAndThreads() {
    let review = notificationPlan(for: .reviewRequested(pull(231)))
    #expect(review.level == .active && review.title == "devon requested your review" && review.thread == "r" && review.body == "r #231: Title 231")
    let failed = notificationPlan(for: .checksFailed(pull(88, checks: .failure, counts: CheckCounts(passed: 3, failed: 1, pending: 0))))
    #expect(failed.level == .active && failed.body == "r: 1 of 4 failed." && failed.actions.first?.target == .web(url: "https://github.com/o/r/pull/88/checks"))
    let pushed = notificationPlan(for: .pushFinished(repoName: "r", repoPath: "/r", branch: "x", remote: "origin", commits: 2))
    #expect(pushed.level == .passive && pushed.title == "Pushed 2 commits" && pushed.body == "x to origin")
  }

  @Test func noticesAreSkippedWhenAlreadyInFront() {
    let plan = notificationPlan(for: .reviewRequested(pull(1)))
    #expect(shouldPresent(plan, looking: LookingAt(windowFront: false, notchOpen: false, notchSurface: nil)))
    #expect(!shouldPresent(plan, looking: LookingAt(windowFront: true, notchOpen: false, notchSurface: nil)))
    #expect(!shouldPresent(plan, looking: LookingAt(windowFront: false, notchOpen: true, notchSurface: .pulls)))
    #expect(shouldPresent(plan, looking: LookingAt(windowFront: false, notchOpen: true, notchSurface: .graph)))
  }
}

@Suite struct OperationActionTests {
  @Test func continueIsRefusedWhileAFileIsUnmerged() async throws {
    let repo = try await Scenario.conflict(.merge)
    await #expect(throws: ActionRefused.self) { try await continueOperation(repo.git, kind: .merge) }
    #expect(try await readStatus(repo.git).operation == .merge)
  }

  @Test func continueFinishesARebaseOnceTheFileIsResolved() async throws {
    let repo = try await Scenario.conflict(.rebase)
    try repo.write("c.txt", "resolved\n")
    try await stage(repo.git, paths: ["c.txt"])
    try await continueOperation(repo.git, kind: .rebase)
    let status = try await readStatus(repo.git)
    #expect(status.operation == nil && status.conflicted.isEmpty)
  }

  @Test func abortPutsTheRepositoryBack() async throws {
    for kind in [OperationKind.merge, .rebase, .cherryPick, .revert] {
      let repo = try await Scenario.conflict(kind)
      #expect(try await readStatus(repo.git).operation == kind)
      try await abortOperation(repo.git, kind: kind)
      let status = try await readStatus(repo.git)
      #expect(status.operation == nil && status.conflicted.isEmpty, "\(kind)")
    }
  }

  @Test func theWarningNamesWhatIsThrownAway() {
    for kind in [OperationKind.merge, .rebase, .cherryPick, .revert] { #expect(abortWarning(kind: kind).contains("thrown away")) }
  }
}
