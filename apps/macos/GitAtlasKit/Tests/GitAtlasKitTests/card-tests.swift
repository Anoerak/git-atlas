import Foundation
import Testing
@testable import GitAtlasKit

@Suite(.callsNode)
struct CardParityTests {
  @Test(.enabled(if: ExtensionDump.available, "node or the extension is not available")) func theSmallParsersMatchTheExtension() throws {
    let listing = "refs/heads/main\nrefs/heads/feature/x\n refs/remotes/origin/main \nrefs/remotes/origin/HEAD\nrefs/tags/v1\nrefs/tags/v2.0\nrefs/stash\n\n"
    let theirs = try #require(extensionCall("core/git/parse-contains.ts", "parseContaining", [listing]) as? [String: [String]])
    let ours = parseContaining(listing)
    #expect(ours.branches == theirs["branches"] && ours.remotes == theirs["remotes"] && ours.tags == theirs["tags"])

    for text in ["", "[ahead 2]", "[behind 3]", "[ahead 2, behind 11]", "[gone]", "[ahead 1, gone]"] {
      let their = try #require(extensionCall("core/git/parse-track.ts", "parseTrack", [text]) as? [String: Any])
      let our = parseTrackState(text)
      #expect(our.ahead == their["ahead"] as? Int && our.behind == their["behind"] as? Int && our.gone == their["gone"] as? Bool, "track \(text)")
    }

    let now = 1_800_000_000
    let times = [now, now - 3600, now - 86_400, now - 2 * 86_400, now - 5 * 86_400, now - 13 * 86_400, now - 14 * 86_400, now - 20 * 86_400, now + 500]
    #expect(bucketActivity(times, now: now) == (try #require(extensionCall("core/tree/activity.ts", "bucketActivity", [times, now]) as? [Int])))
  }
}

struct CardReadTests {
  @Test func aCommitCardNamesTheBranchesRemotesAndTagsThatReachIt() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one", file: "a.txt", text: "1\n")
    let first = try await repo.head()
    try await repo.sh("tag", "v1")
    try await repo.commit("two")
    _ = try await repo.addOrigin()
    try await repo.sh("branch", "topic", first)
    try await repo.sh("fetch", "-q", "origin")
    let card = try await readCommitCard(repo.git, hash: first)
    #expect(card.view.detail.subject == "one")
    #expect(card.refs.branches == ["main", "topic"] && card.refs.remotes == ["origin/main"] && card.refs.tags == ["v1"])
    #expect(try await readCommitCard(repo.git, hash: try await repo.head()).refs.tags.isEmpty)
  }

  @Test func aBranchCardHasTheLastCommitTheUpstreamStateAndTheLocalWork() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    _ = try await repo.addOrigin()
    try await repo.sh("branch", "-q", "-u", "origin/main", "main")
    try await repo.commit("two")
    try await repo.commit("three")
    try repo.write("loose.txt", "x\n")
    try await repo.sh("branch", "lonely")
    let now = Int(Date().timeIntervalSince1970)

    let card = try await readBranchCard(repo.git, name: "main", now: now)
    #expect(card.current && !card.isRemote && card.subject == "three" && card.author == "Ada Lovelace")
    #expect(card.upstream == BranchTrack(name: "origin/main", ahead: 2, behind: 0, gone: false))
    #expect(card.local == LocalState(staged: 0, changed: 0, untracked: 1, stashes: 0))
    #expect(card.activity.count == 7)

    let other = try await readBranchCard(repo.git, name: "lonely", now: now)
    #expect(!other.current && other.upstream == nil && other.local == nil)
    let remote = try await readBranchCard(repo.git, name: "origin/main", now: now)
    #expect(remote.isRemote && remote.subject == "one")
    #expect(await refused { _ = try await readBranchCard(repo.git, name: "nope", now: now) } != nil)
  }

  @Test func aBranchCardComparesWithTheMainBranchAndTriesTheMerge() async throws {
    let repo = try await FixtureRepo.conflicting()
    // The fixture's commits are dated shortly after 1_700_000_000.
    let now = 1_700_002_000
    let other = try await readBranchCard(repo.git, name: "other", now: now)
    #expect(other.base == "main" && other.baseAhead == 1 && other.baseBehind == 1)
    #expect(other.merge == .conflict && other.conflicts == ["a.txt"])
    #expect(other.startedTime != nil)
    // The branch's own commits count for the activity, not the ones it shares with main.
    #expect(other.activityTotal == 1)

    let main = try await readBranchCard(repo.git, name: "main", now: now)
    #expect(main.merge == .itself && main.baseAhead == nil && main.startedTime == nil)
    #expect(main.activityTotal == 2)
  }

  @Test func aBranchWithNothingNewIsMergedAndACleanOneMergesCleanly() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("one")
    try await repo.sh("branch", "-q", "done")
    try await repo.sh("checkout", "-q", "-b", "extra")
    try await repo.commit("extra work", file: "x.txt", text: "x\n")
    try await repo.sh("checkout", "-q", "main")
    try await repo.commit("two", file: "y.txt", text: "y\n")
    let now = Int(Date().timeIntervalSince1970)

    let done = try await readBranchCard(repo.git, name: "done", now: now)
    #expect(done.merge == .merged && done.baseAhead == 0 && done.baseBehind == 1 && done.startedTime == nil)
    let extra = try await readBranchCard(repo.git, name: "extra", now: now)
    #expect(extra.merge == .clean && extra.conflicts.isEmpty && extra.baseAhead == 1)
  }
}
