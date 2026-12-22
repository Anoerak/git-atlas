import Foundation
import Testing
@testable import GitAtlasKit

private let dump = GithubDump.result

private func urls(_ prs: [PullRequest]) -> [String] { prs.map(\.url) }
private func strings(_ json: JSON) -> [String] { json.array.compactMap(\.string) }

private func projection(_ sections: SectionMap) -> [String: [String: [String]]] {
  var out: [String: [String: [String]]] = [:]
  for (id, section) in sections {
    var parts: [String: [String]] = ["urls": urls(section.prs)]
    for (index, group) in section.repos.enumerated() { parts["group\(index)"] = [group.repo, group.label] + urls(group.prs) }
    out[id.rawValue] = parts
  }
  return out
}

private func theirProjection(_ json: JSON) -> [String: [String: [String]]] {
  var out: [String: [String: [String]]] = [:]
  for id in SectionID.allCases {
    let section = json[id.rawValue]
    var parts: [String: [String]] = ["urls": strings(section["urls"])]
    for (index, group) in section["groups"].array.enumerated() { parts["group\(index)"] = [group["repo"].string ?? "", group["label"].string ?? ""] + strings(group["urls"]) }
    out[id.rawValue] = parts
  }
  return out
}

private func attention(_ json: JSON) -> Attention {
  Attention(total: json["total"].int ?? -1, reviewRequests: json["reviewRequests"].int ?? -1, needsAttention: json["needsAttention"].int ?? -1, otherUnread: json["otherUnread"].int ?? -1)
}

// The mapper, the sections, the filters and the helpers equal what the PR Overview extension computes on the same data.
@Suite(.enabled(if: GithubDump.available, "needs node and the pr-overview extension next to this project"))
struct GithubParityTests {
  private let mine = dump["input"]["mine"].array.compactMap(mapSearchNode)
  private let review = dump["input"]["review"].array.compactMap(mapSearchNode)
  private let notifications = dump["input"]["notifications"].array.compactMap(mapNotification)

  @Test func theDumpRan() { #expect(dump.isObject) }

  @Test func searchNodesMapToTheSamePullRequests() throws {
    #expect(mine == (try GithubDump.decode([PullRequest].self, dump["prs"]["mine"])))
    #expect(review == (try GithubDump.decode([PullRequest].self, dump["prs"]["review"])))
    #expect(mine.count == 7 && review.count == 6, "the odd nodes (an issue, a node with no url, null) are dropped")
  }

  @Test func notificationsMapToTheSameThreads() throws {
    #expect(notifications == (try GithubDump.decode([GithubNotification].self, dump["notifications"])))
    #expect(notifications.count == 9)
  }

  @Test func theRowStateMatches() {
    for entry in dump["states"].array {
      let pr = (mine + review).first { $0.url == entry["url"].string }
      #expect(pr.map { prState($0).rawValue } == entry["state"].string, "\(entry["url"].string ?? "")")
    }
  }

  @Test func theSearchQueriesMatch() {
    for entry in dump["jobs"].array {
      let scope = SearchScope(repos: strings(entry["scope"]["repos"]), orgs: strings(entry["scope"]["orgs"]))
      let ours = buildSearchJobs(scope).map { "\($0.kind == .mine ? "mine" : "review"): \($0.query)" }
      let theirs = entry["jobs"].array.map { "\($0["kind"].string ?? ""): \($0["query"].string ?? "")" }
      // The extension has no unscoped search; ours is the same query without qualifiers.
      if scope.repos.isEmpty && scope.orgs.isEmpty {
        #expect(ours == ["mine: is:pr is:open sort:updated-desc author:@me", "review: is:pr is:open -is:draft sort:updated-desc review-requested:@me"])
      } else {
        #expect(ours == theirs)
      }
    }
  }

  @Test func sectionsCountsAndAttentionMatch() {
    for entry in dump["groupings"].array {
      let options = entry["options"]
      let sections = groupPullRequests(mine: mine, review: review, staleDays: options["staleDays"].int ?? 30, ignoreBots: options["ignoreBots"].bool == true, now: GithubDump.now)
      #expect(projection(sections) == theirProjection(entry["sections"]), "\(options)")
      let counts = summarizeCounts(sections)
      #expect([counts.mine, counts.failing, counts.review] == [entry["counts"]["mine"].int, entry["counts"]["failing"].int, entry["counts"]["review"].int])
      #expect(summarizeAttention(sections, notifications: notifications) == attention(entry["attention"]))
      #expect(summarizeAttention(sections, notifications: []) == attention(entry["attentionNoNotifications"]))
      #expect(summarizeAttention(nil, notifications: notifications) == attention(entry["attentionUndefined"]))
    }
  }

  @Test func theTableFiltersMatch() {
    for entry in dump["prViews"].array {
      let view = PrView(json: entry["view"])
      #expect(urls((mine + review).filter(view.matches)) == strings(entry["urls"]), "\(entry["view"])")
    }
  }

  @Test func theInboxFiltersMatch() {
    for entry in dump["notificationViews"].array {
      let view = NotificationView(json: entry["view"])
      #expect(view.filter(notifications).map(\.id) == strings(entry["ids"]), "\(entry["view"])")
    }
  }

  @Test func hostsAndEndpointsMatch() {
    for entry in dump["endpoints"].array {
      let host = entry["host"].string ?? ""
      #expect(GitHubEndpoints.normalizeHost(host) == entry["normalized"].string)
      let endpoints = GitHubEndpoints(host: host)
      #expect(endpoints.graphql.absoluteString == entry["graphql"].string)
      #expect(endpoints.rest.absoluteString == entry["rest"].string)
    }
  }

  @Test func remoteUrlsPatternsLabelsAndAgesMatch() {
    for entry in dump["remotes"].array {
      let ours = parseRemoteURL(entry["url"].string ?? "")
      let ref = entry["ref"]
      #expect(ours.map { [$0.host, $0.owner, $0.name] } == (ref.isNull ? nil : [ref["host"].string ?? "", ref["owner"].string ?? "", ref["name"].string ?? ""]), "\(entry["url"])")
    }
    for entry in dump["patterns"].array {
      #expect(matchesRepoPattern(entry["slug"].string ?? "", entry["pattern"].string ?? "") == entry["matches"].bool, "\(entry["pattern"])")
    }
    for entry in dump["labels"].array {
      var theirs: [String: String] = [:]
      if case .object(let object) = entry["labels"] { theirs = object.compactMapValues(\.string) }
      #expect(repoLabels(strings(entry["repos"])) == theirs)
    }
    for entry in dump["ages"].array {
      #expect(formatAge(entry["timestamp"].string ?? "", now: GithubDump.now) == entry["age"].string, "\(entry["timestamp"])")
    }
  }
}
