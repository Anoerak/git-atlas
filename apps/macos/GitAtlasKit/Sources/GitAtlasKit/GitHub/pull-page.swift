import Foundation

func htmlEscape(_ text: String) -> String {
  var out = ""
  out.reserveCapacity(text.count)
  for character in text {
    switch character {
    case "&": out += "&amp;"
    case "<": out += "&lt;"
    case ">": out += "&gt;"
    case "\"": out += "&quot;"
    case "'": out += "&#39;"
    default: out.append(character)
    }
  }
  return out
}

public struct PullPageInput {
  public var conversation: PullConversation
  public var checks: [CheckItem]
  public var reviewDecision: ReviewState
  public var mergeable: MergeableState
  public var dark: Bool
  // "3 days ago" for a GitHub timestamp.
  public var ago: (String) -> String
  // The review threads that can be answered or resolved, and the key their links carry. No key, no links.
  public var threadActions: [String: PullActions.Thread] = [:]
  public var actionKey = ""

  public init(conversation: PullConversation, checks: [CheckItem], reviewDecision: ReviewState, mergeable: MergeableState, dark: Bool, ago: @escaping (String) -> String) {
    self.conversation = conversation
    self.checks = checks
    self.reviewDecision = reviewDecision
    self.mergeable = mergeable
    self.dark = dark
    self.ago = ago
  }
}

// The page GitHub's conversation tab would show, built from what GitHub sent. Every value is escaped, except the `bodyHTML` fields, which are
// GitHub's own sanitised HTML. The page also carries a policy that allows no script, no frame and no form, and images only from https.
public func pullPageHTML(_ input: PullPageInput) -> String {
  let c = input.conversation
  var body = header(c)
  if !c.labels.isEmpty { body += "<div class=\"labels\">" + c.labels.map(labelHTML).joined() + "</div>" }
  body += comment(author: c.author, avatar: c.avatarUrl, when: "commented \(input.ago(c.createdAt))", association: "", html: c.descriptionHTML, empty: "No description provided.")
  var timeline: [(date: String, html: String)] = c.comments.map { ($0.createdAt, comment(author: $0.author, avatar: $0.avatarUrl, when: "commented \(input.ago($0.createdAt))", association: $0.association, html: $0.html, empty: "")) }
  timeline += c.reviews.map { ($0.submittedAt, reviewHTML($0, ago: input.ago)) }
  timeline += c.threads.map { (($0.comments.first?.createdAt ?? ""), threadHTML($0, ago: input.ago, links: threadLinks($0.id, input))) }
  body += timeline.sorted { $0.date < $1.date }.map(\.html).joined()
  let hidden = (c.commentCount - c.comments.count) + (c.reviewCount - c.reviews.count) + (c.threadCount - c.threads.count)
  if hidden > 0 { body += "<div class=\"more\">\(hidden) more \(hidden == 1 ? "item is" : "items are") on GitHub.</div>" }
  body += mergeBox(input)
  return """
  <!doctype html><html><head><meta charset="utf-8">
  <meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src https: http://127.0.0.1:* data:; style-src 'unsafe-inline'">
  <style>\(pullPageCSS(dark: input.dark))</style></head><body><div class="wrap">\(body)</div></body></html>
  """
}

private func header(_ c: PullConversation) -> String {
  let (cls, text) = c.isDraft && c.state == .open ? ("draft", "Draft") : (c.state == .merged ? ("merged", "Merged") : (c.state == .closed ? ("closed", "Closed") : ("open", "Open")))
  let commits = "\(c.commitCount) \(c.commitCount == 1 ? "commit" : "commits")"
  let verb = c.state == .merged ? "merged" : "wants to merge"
  return """
  <h1>\(htmlEscape(c.title)) <span class="num">#\(c.number)</span></h1>
  <div class="meta"><span class="state \(cls)">\(text)</span><span><b>\(htmlEscape(c.author))</b> \(verb) \(commits) into <code>\(htmlEscape(c.base))</code> from <code>\(htmlEscape(c.branch))</code></span></div>
  """
}

private func labelHTML(_ label: PullLabel) -> String {
  let style = label.color.isEmpty ? "" : " style=\"background:#\(label.color)\""
  return "<span class=\"label\"\(style)>\(htmlEscape(label.name))</span>"
}

private func avatar(_ url: String) -> String {
  url.hasPrefix("https://") || url.hasPrefix("http://127.0.0.1") ? "<img class=\"av\" src=\"\(htmlEscape(url))\" alt=\"\">" : "<span class=\"av\"></span>"
}

private func comment(author: String, avatar url: String, when: String, association: String, html: String, empty: String) -> String {
  let tag = association.isEmpty ? "" : "<span class=\"assoc\">\(htmlEscape(association))</span>"
  let content = html.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? "<span class=\"empty\">\(empty)</span>" : html
  return "<div class=\"item\">\(avatar(url))<div class=\"box\"><div class=\"boxhead\"><b>\(htmlEscape(author))</b> \(htmlEscape(when))\(tag)</div><div class=\"md\">\(content)</div></div></div>"
}

private func reviewHTML(_ r: PullReview, ago: (String) -> String) -> String {
  let (cls, said): (String, String) = switch r.verdict {
  case .approved: ("verdict-approved", "approved these changes")
  case .changesRequested: ("verdict-changes", "requested changes")
  case .dismissed: ("", "had a review dismissed")
  case .pending: ("", "has a pending review")
  case .commented: ("", "reviewed")
  }
  let box = r.verdict == .approved ? " review-approved" : (r.verdict == .changesRequested ? " review-changes" : "")
  let text = r.html.trimmingCharacters(in: .whitespacesAndNewlines)
  let when = r.submittedAt.isEmpty ? "" : " \(htmlEscape(ago(r.submittedAt)))"
  return "<div class=\"item\">\(avatar(r.avatarUrl))<div class=\"box\(box)\"><div class=\"boxhead\"><b>\(htmlEscape(r.author))</b> <span class=\"\(cls)\">\(said)</span>\(when)</div>"
    + (text.isEmpty ? "" : "<div class=\"md\">\(r.html)</div>") + "</div></div>"
}

private func hunkHTML(_ hunk: String) -> String {
  let lines = hunk.split(separator: "\n", omittingEmptySubsequences: false).suffix(6)
  let rows = lines.map { line -> String in
    let cls = line.hasPrefix("@@") ? "at" : (line.hasPrefix("+") ? "add" : (line.hasPrefix("-") ? "del" : ""))
    return "<div class=\"\(cls)\">\(htmlEscape(String(line)))</div>"
  }
  return "<div class=\"hunk\">\(rows.joined())</div>"
}

private func threadLinks(_ id: String, _ input: PullPageInput) -> String {
  guard !input.actionKey.isEmpty, let may = input.threadActions[id] else { return "" }
  let offered: [(Bool, ThreadAction, String)] = [(may.canReply, .reply, "Reply"), (may.canResolve, .resolve, "Resolve conversation"), (may.canUnresolve, .unresolve, "Unresolve conversation")]
  let links = offered.filter(\.0).map { "<a href=\"\(htmlEscape(threadActionURL($0.1, threadId: id, key: input.actionKey)))\">\($0.2)</a>" }
  return links.isEmpty ? "" : "<div class=\"acts\">" + links.joined() + "</div>"
}

private func threadHTML(_ t: ReviewThread, ago: (String) -> String, links: String) -> String {
  let place = t.line.map { "\(t.path):\($0)" } ?? t.path
  let tags = (t.isResolved ? "<span class=\"tag\">Resolved</span>" : "") + (t.isOutdated ? "<span class=\"tag\">Outdated</span>" : "")
  var html = "<div class=\"thread\"><div class=\"path\">\(htmlEscape(place))\(tags)</div>"
  if let hunk = t.comments.first?.diffHunk, !hunk.isEmpty { html += hunkHTML(hunk) }
  for c in t.comments {
    html += "<div class=\"reply\">\(avatar(c.avatarUrl))<div class=\"body\"><div class=\"who\"><b>\(htmlEscape(c.author))</b> \(htmlEscape(ago(c.createdAt)))</div><div class=\"md\">\(c.html)</div></div></div>"
  }
  return html + links + "</div>"
}

private func mergeBox(_ input: PullPageInput) -> String {
  let c = input.conversation
  func row(_ dot: String, _ title: String, _ sub: String = "") -> String {
    "<div class=\"row\"><span class=\"dot \(dot)\"></span><span><b>\(htmlEscape(title))</b>" + (sub.isEmpty ? "" : " <span class=\"sub\">\(htmlEscape(sub))</span>") + "</span></div>"
  }
  switch c.state {
  case .merged: return "<div class=\"merge\">" + row("ok", "Merged", [c.mergedBy.map { "by \($0)" }, c.mergedAt.map(input.ago)].compactMap { $0 }.joined(separator: " ")) + "</div>"
  case .closed: return "<div class=\"merge\">" + row("bad", "Closed without merging", c.closedAt.map(input.ago) ?? "") + "</div>"
  case .open: break
  }
  var rows = ""
  switch input.reviewDecision {
  case .approved: rows += row("ok", "Changes approved")
  case .changesRequested: rows += row("bad", "Changes requested", "Reviewers asked for changes before it can merge.")
  case .required: rows += row("wait", "Review required", "A review is needed before it can merge.")
  default: break
  }
  if !input.checks.isEmpty {
    let failed = input.checks.filter { $0.status == .failed }.count
    let pending = input.checks.filter { $0.status == .running || $0.status == .queued }.count
    if failed > 0 { rows += row("bad", "\(failed) of \(input.checks.count) checks failed") }
    else if pending > 0 { rows += row("wait", "\(pending) of \(input.checks.count) checks still running") }
    else { rows += row("ok", "All checks have passed", "\(input.checks.count) successful checks") }
  }
  switch (c.isDraft, c.mergeStatus, input.mergeable) {
  case (true, _, _): rows += row("none", "This pull request is still a draft")
  case (_, "DIRTY", _), (_, _, .conflicting): rows += row("bad", "This branch has conflicts that must be resolved")
  case (_, "BEHIND", _): rows += row("wait", "This branch is out of date with the base branch")
  case (_, "BLOCKED", _): rows += row("wait", "Merging is blocked", "Required reviews or checks are missing.")
  case (_, "CLEAN", _), (_, _, .mergeable): rows += row("ok", "This branch has no conflicts with the base branch")
  default: break
  }
  return rows.isEmpty ? "" : "<div class=\"merge\">\(rows)</div>"
}
