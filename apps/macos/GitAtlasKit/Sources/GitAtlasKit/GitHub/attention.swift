import Foundation

// What is waiting for the user, counted once however many places mention it.
public struct Attention: Sendable, Equatable {
  public var total: Int
  // Pull requests someone asked me to review.
  public var reviewRequests: Int
  // My own open pull requests with failing checks, requested changes or a merge conflict.
  public var needsAttention: Int
  // Unread notifications that are not about one of the pull requests above.
  public var otherUnread: Int
}

// Pull requests and issues share one number sequence per repository, so this names a thread uniquely.
private func threadKey(_ repo: String, _ number: Int) -> String { "\(repo)#\(number)" }

// A review request is both a pull request in "Waiting for my review" and a notification about it, so the notification is
// not counted again. Unread notifications about anything else are added one by one.
public func summarizeAttention(_ sections: SectionMap?, notifications: [GithubNotification]) -> Attention {
  let review = sections?[.review]?.prs ?? []
  let attention = (sections?[.mine]?.prs ?? []).filter(needsAttention)
  let counted = Set((review + attention).map { threadKey($0.repo, $0.number) })
  var others = Set<String>()
  for item in notifications where item.unread {
    let key = item.number.map { threadKey(item.repo, $0) } ?? "notification:\(item.id)"
    if !counted.contains(key) { others.insert(key) }
  }
  return Attention(total: counted.count + others.count, reviewRequests: review.count, needsAttention: attention.count, otherUnread: others.count)
}
