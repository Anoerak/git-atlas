import Foundation

// Made-up activities for the preview in Settings. What builds the real ones builds these, so their words and symbols are the ones the
// notch will show.
public enum ActivitySamples {
  // One for each kind asked for, in the order Settings lists the kinds.
  public static func list(_ shows: (ActivityKind) -> Bool) -> [Activity] {
    ActivityKind.allCases.filter(shows).compactMap(sample)
  }

  // What the two flanks show at one step of a preview that goes through the samples one after the other.
  public static func pair(_ samples: [Activity], step: Int) -> (left: Activity?, right: Activity?) {
    guard samples.count > 1 else { return (samples.first, nil) }
    return (samples[step % samples.count], samples[(step + 1) % samples.count])
  }

  static func sample(_ kind: ActivityKind) -> Activity? {
    switch kind {
    case .operation: operationActivity(repoName: "harbor", repoPath: "/sample/harbor", status: stoppedRebase)
    case .push: pushActivity(PushProcess(pid: 0, seconds: 3, remote: "origin", branch: "main", directory: nil), repoName: "harbor", repoPath: nil, branch: "main")
    case .checks: checksActivity(pull, detail: nil)
    case .merged: mergedActivity(merged)
    case .reviewRequested: reviewRequestedActivity(pull)
    }
  }

  private static var stoppedRebase: StatusData {
    let conflicted = ["limits.swift", "queue.swift"].map { FileChange(path: $0, oldPath: nil, status: .U, additions: nil, deletions: nil) }
    let rebase = RebaseProgress(step: 2, total: 5, branch: "feature/limiter", onto: "main", stoppedHash: nil, stoppedSubject: "", reason: .conflict, autostash: false)
    return StatusData(branch: nil, upstream: nil, ahead: 0, behind: 0, headHash: nil, operation: .rebase, rebase: rebase, fetchedAt: nil,
      staged: [], changed: [], untracked: [], conflicted: conflicted)
  }

  private static var pull: PullRequest {
    PullRequest(number: 42, title: "Add the bucket", url: "https://example.invalid/harbor/pull/42", repo: "sample/harbor", isDraft: false,
      createdAt: "2026-12-01T10:00:00Z", updatedAt: "2026-12-01T10:00:00Z", author: "devon", authorIsBot: false, branch: "bucket",
      isCrossRepository: false, labels: [], mergeable: .mergeable, checks: .pending, checkCounts: CheckCounts(passed: 2, failed: 0, pending: 3),
      review: .none, hasPendingReviewRequests: false)
  }

  private static var merged: PullRequestDetail {
    PullRequestDetail(number: 41, repo: "sample/harbor", title: "Count the requests", url: "https://example.invalid/harbor/pull/41", state: .merged,
      isDraft: false, author: "devon", createdAt: "2026-12-01T10:00:00Z", branch: "count", base: "main", additions: 24, deletions: 3,
      changedFiles: 2, reviewDecision: .approved, mergeable: .mergeable, requestedReviewers: [], checks: [])
  }
}
