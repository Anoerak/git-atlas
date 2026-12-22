import Foundation

private func name(_ kind: OperationKind) -> String {
  switch kind {
  case .merge: "Merge"
  case .rebase: "Rebase"
  case .cherryPick: "Cherry-pick"
  case .revert: "Revert"
  }
}

// A rebase, merge, cherry-pick or revert that git has stopped. It lasts until the operation is finished, whatever the files say.
public func operationActivity(repoName: String, repoPath: String, status: StatusData) -> Activity? {
  guard let kind = status.operation else { return nil }
  let files = status.conflicted.map(\.path)
  let rebase = status.rebase
  let stopped = rebase?.reason == .failed ? "failed" : rebase?.reason == .edit ? "waiting for an edit" : files.isEmpty ? "ready to continue" : "stopped"
  // During a rebase HEAD is detached; the branch being rebased is in git's own state files.
  let branch = status.branch ?? rebase?.branch
  let where_ = [branch, rebase?.onto].compactMap { $0 }
  let subtitle = kind == .rebase && where_.count == 2 ? "\(where_[0]) onto \(where_[1])" : (branch ?? "detached HEAD")
  let body = OperationBody(
    kind: kind, step: rebase?.step, total: rebase?.total, branch: branch, onto: rebase?.onto,
    stoppedHash: rebase?.stoppedHash, stoppedSubject: rebase?.stoppedSubject, files: files, reason: rebase?.reason)
  return Activity(
    id: "operation:\(repoPath)", kind: .operation, repoName: repoName, repoPath: repoPath,
    title: "\(name(kind)) \(stopped)", subtitle: subtitle, symbol: "arrow.triangle.pull",
    count: files.isEmpty ? nil : String(files.count), tint: files.isEmpty ? .running : .alert, urgency: 100, lasts: nil,
    body: .operation(body))
}
