import Foundation
import GitAtlasKit

struct TableGroup: Identifiable {
  let title: String
  let prs: [PullRequest]
  var id: String { title }
}

struct PullsSummary {
  var open = 0
  var needYou = 0
  var failing = 0
  var changesRequested = 0
}

private let staleDays = 30

extension GitHubModel {
  var attention: Attention { summarizeAttention(sections, notifications: countedInbox) }

  var summary: PullsSummary {
    guard let sections else { return PullsSummary() }
    let mine = sections[.mine]?.prs ?? []
    let attention = attention
    return PullsSummary(open: count(.allOpen), needYou: attention.reviewRequests + attention.needsAttention, failing: summarizeCounts(sections).failing, changesRequested: mine.filter { $0.review == .changesRequested }.count)
  }

  // The rows of a sidebar item, before the table's own filters.
  private func baseGroups(_ scope: PullsScope) -> [TableGroup] {
    guard let sections else { return [] }
    func prs(_ id: SectionID) -> [PullRequest] { sections[id]?.prs ?? [] }
    func title(_ id: SectionID) -> String { id.title(staleDays: staleDays).uppercased() }
    switch scope {
    case .needsYou: return [TableGroup(title: title(.review), prs: prs(.review)), TableGroup(title: String(localized: "MY PULL REQUESTS NEEDING ATTENTION"), prs: prs(.mine).filter(needsAttention))]
    case .mine: return [TableGroup(title: title(.mine), prs: prs(.mine))]
    case .drafts: return [TableGroup(title: title(.drafts), prs: prs(.drafts))]
    case .allOpen: return [TableGroup(title: title(.review), prs: prs(.review)), TableGroup(title: title(.mine), prs: prs(.mine)), TableGroup(title: title(.old), prs: prs(.old)), TableGroup(title: title(.drafts), prs: prs(.drafts))]
    }
  }

  func count(_ scope: PullsScope) -> Int { baseGroups(scope).reduce(0) { $0 + $1.prs.count } }

  // The rows the table shows: the table's filters and search applied. The table orders them. Empty groups are left out.
  func groups(_ scope: PullsScope, on pages: PageState) -> [TableGroup] {
    let text = pages.pullsFilter.trimmingCharacters(in: .whitespaces).lowercased().replacingOccurrences(of: "#", with: "")
    func matches(_ pr: PullRequest) -> Bool {
      pages.prView.matches(pr) && (text.isEmpty || pr.title.lowercased().contains(text) || String(pr.number).contains(text) || pr.repo.lowercased().contains(text) || pr.author.lowercased().contains(text))
    }
    return baseGroups(scope).map { TableGroup(title: $0.title, prs: $0.prs.filter(matches)) }.filter { !$0.prs.isEmpty }
  }

  func allPulls() -> [PullRequest] {
    guard let sections else { return [] }
    return SectionID.allCases.filter { $0 != .waiting }.flatMap { sections[$0]?.prs ?? [] }
  }

  func pull(url: String?) -> PullRequest? { url.flatMap { url in allPulls().first { $0.url == url } } }

  func refreshPulls() async {
    guard isSignedIn, !pullsLoading else { return }
    pullsLoading = true
    defer { pullsLoading = false }
    do {
      let result = try await fetchPullRequests(client(), scope: FetchScope())
      sections = groupPullRequests(mine: result.mine, review: result.review, staleDays: staleDays, ignoreBots: false, now: AppClock.now)
      pullsRefreshed = AppClock.now
      pullsError = nil
      samlBlocked = result.samlBlocked
      pullsNote = result.samlBlocked ? String(localized: "Some organisations need the token authorised for SAML single sign-on, so their pull requests are missing.") : result.warnings.first
      localRepos = await detectLocalRepos()
      onPulls?(result.mine, result.review)
    } catch {
      let text = handle(error)
      if !text.isEmpty { pullsError = text }
    }
  }

  // owner/name (lower case) of the repositories open in Git Atlas, so a pull request can be shown in the graph.
  private func detectLocalRepos() async -> [String: String] {
    let host = host
    var found: [String: String] = [:]
    for path in repoPaths() {
      for slug in await readRemoteSlugs(GitRunner(cwd: path), host: host) { found[slug.lowercased()] = path }
    }
    return found
  }
}
