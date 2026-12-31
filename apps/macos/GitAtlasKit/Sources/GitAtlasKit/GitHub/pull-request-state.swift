import Foundation

// Where a pull request is in its life, which is what the row icon shows. CI and conflicts are separate.
public enum PrState: String, Sendable, CaseIterable {
  case draft, waiting, changesRequested, approved, open

  public var text: String {
    switch self {
    case .draft: String(localized: "Draft", bundle: .module)
    case .waiting: String(localized: "Waiting for review", bundle: .module)
    case .changesRequested: String(localized: "Changes requested", bundle: .module)
    case .approved: String(localized: "Approved", bundle: .module)
    case .open: String(localized: "state.open", defaultValue: "Open", bundle: .module)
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
  case .failure: String(localized: "checks failing", bundle: .module)
  case .pending: String(localized: "checks running", bundle: .module)
  case .success: String(localized: "checks passing", bundle: .module)
  case .none: String(localized: "no checks", bundle: .module)
  }
}

public func reviewText(_ review: ReviewState) -> String {
  switch review {
  case .approved: String(localized: "approved", bundle: .module)
  case .changesRequested: String(localized: "changes requested", bundle: .module)
  case .required: String(localized: "review required", bundle: .module)
  case .none: String(localized: "no review yet", bundle: .module)
  }
}
