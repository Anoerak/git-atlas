import Foundation

// Where a pull request is in its life, which is what the row icon shows. CI and conflicts are separate.
public enum PrState: String, Sendable, CaseIterable {
  case draft, waiting, changesRequested, approved, open

  public var text: String {
    switch self {
    case .draft: "Draft"
    case .waiting: "Waiting for review"
    case .changesRequested: "Changes requested"
    case .approved: "Approved"
    case .open: "Open"
    }
  }
}

// A draft is not up for review yet, so it comes first. "Open" is a pull request nobody was asked to review.
public func prState(_ pr: PullRequest) -> PrState {
  if pr.isDraft { return .draft }
  if pr.review == .changesRequested { return .changesRequested }
  if pr.review == .approved { return .approved }
  if pr.review == .required || pr.hasPendingReviewRequests { return .waiting }
  return .open
}

// Something the author or a reviewer has to act on: a red build, a reviewer's change request or a merge conflict.
public func needsAttention(_ pr: PullRequest) -> Bool {
  pr.checks == .failure || pr.review == .changesRequested || pr.mergeable == .conflicting
}

public func checksText(_ checks: ChecksState) -> String {
  switch checks {
  case .failure: "checks failing"
  case .pending: "checks running"
  case .success: "checks passing"
  case .none: "no checks"
  }
}

public func reviewText(_ review: ReviewState) -> String {
  switch review {
  case .approved: "approved"
  case .changesRequested: "changes requested"
  case .required: "review required"
  case .none: "no review yet"
  }
}
