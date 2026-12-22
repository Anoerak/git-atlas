import Testing
@testable import GitAtlasKit

private func entry(_ hash: String, _ parents: [String], wip: Bool = false) -> LayoutEntry { LayoutEntry(hash: hash, parents: parents, wip: wip) }

struct LayoutTests {
  @Test func aStraightHistoryStaysInOneLane() {
    let layout = layoutGraph([entry("c", ["b"]), entry("b", ["a"]), entry("a", [])])
    #expect(layout.rows.map(\.column) == [0, 0, 0])
    #expect(layout.laneCount == 1)
    #expect(layout.rows[0].segments.map(\.kind) == [.out])
    #expect(layout.rows[1].segments.map(\.kind) == [.into, .out])
    #expect(layout.rows[2].segments.map(\.kind) == [.into])
  }

  @Test func aMergeOpensASecondLaneThatConvergesOnTheCommonAncestor() {
    let layout = layoutGraph([entry("m", ["a", "b"]), entry("a", ["base"]), entry("b", ["base"]), entry("base", [])])
    #expect(layout.rows.map(\.column) == [0, 0, 1, 0])
    #expect(layout.rows[0].merge)
    #expect(layout.laneCount == 2)
    #expect(layout.rows[3].segments.filter { $0.kind == .into }.map { [$0.from, $0.to] } == [[0, 0], [1, 0]])
    #expect(layout.rows[0].color != layout.rows[2].color)
  }

  @Test func aFreeLaneIsReusedOnceEveryBranchHasEnded() {
    let layout = layoutGraph([entry("m", ["a", "b"]), entry("b", ["base"]), entry("a", ["base"]), entry("base", []), entry("x", ["y"]), entry("y", [])])
    #expect(layout.rows[4].column == 0)
    #expect(layout.laneCount == 2)
  }

  @Test func theUncommittedRowIsDashedAndHandsARealColourToTheCommitBelow() {
    let layout = layoutGraph([entry("wip", ["head"], wip: true), entry("head", ["root"]), entry("root", [])])
    let out = layout.rows[0].segments.first { $0.kind == .out }!
    #expect(out.dashed)
    #expect(out.color == wipColor)
    #expect(layout.rows[0].color == wipColor)
    #expect(layout.rows[1].color >= 0)
    #expect(layout.rows[1].column == 0)
  }

  @Test func laneColoursCyclethroughThePalette() {
    let entries = (0..<8).map { entry("t\($0)", ["root"]) }
    let layout = layoutGraph(entries + [entry("root", [])], paletteSize: 6)
    #expect(layout.rows.allSatisfy { $0.color < 6 })
    #expect(layout.rows[6].color == 0)
  }

  @Test func aLaneStaysOpenForAParentThatIsNotInTheLoadedPage() {
    let layout = layoutGraph([entry("a", ["cut-off"]), entry("b", [])])
    #expect(layout.rows[1].column == 1)
    #expect(layout.rows[1].segments.map(\.kind) == [.through])
  }
}

private func ref(_ name: String, kind: RefKind = .branch, hash: String, current: Bool = false, upstream: String? = nil, remote: String? = nil) -> RefRecord {
  RefRecord(fullName: "", name: name, kind: kind, hash: hash, current: current, upstream: upstream, ahead: 0, behind: 0, merged: false, remote: remote)
}

private let refs = RefsData(
  branches: [ref("main", hash: "h1", current: true, upstream: "origin/main"), ref("topic", hash: "h2")],
  remotes: [ref("origin/main", kind: .remote, hash: "h1", remote: "origin"), ref("origin/only", kind: .remote, hash: "h2", remote: "origin")],
  remoteNames: ["origin"], tags: [ref("v1", kind: .tag, hash: "h1")],
  stashes: [StashRecord(ref: "stash@{0}", hash: "s", base: "h2", message: "WIP", time: 1)],
  head: HeadInfo(name: "main", hash: "h1")
)

private func commit(_ hash: String, _ parents: [String], _ subject: String, email: String = "") -> CommitRecord {
  CommitRecord(hash: hash, parents: parents, authorName: "Ada", authorEmail: email, authorTime: 100, subject: subject)
}

struct RowsTests {
  @Test func aLocalBranchAndItsUpstreamOnOneCommitBecomeASingleBadge() {
    let badges = badgesFor("h1", indexBadges(refs, showTags: true, showStashes: true))
    #expect(badges.map(\.label) == ["main", "v1"])
    #expect(badges.map(\.kind) == [.head, .tag])
    #expect(badges[0].both)
  }

  @Test func remoteOnlyBranchesAndStashesKeepTheirOwnBadgesAndTagsCanBeHidden() {
    #expect(badgesFor("h2", indexBadges(refs, showTags: false, showStashes: true)).map(\.kind) == [.local, .remote, .stash])
    #expect(!badgesFor("h1", indexBadges(refs, showTags: false, showStashes: false)).contains { $0.kind == .tag })
  }

  @Test func aDetachedHeadGetsAHeadBadgeOnItsCommit() {
    var detached = refs
    detached.branches = []
    detached.head = HeadInfo(name: nil, hash: "h2")
    #expect(badgesFor("h2", indexBadges(detached, showTags: true, showStashes: true))[0].label == "HEAD")
  }

  @Test func graphRowsPutTheUncommittedRowFirstAndCarryBadges() {
    let data = buildGraphRows(RowsInput(commits: [commit("h1", ["h2"], "Top"), commit("h2", [], "Root")], refs: refs, wip: WipSummary(staged: 1, changed: 0, untracked: 2), hasMore: false, showTags: true, showStashes: true, avatarKey: { _ in "" }))
    #expect(data.rows.count == 3)
    #expect(data.rows[0].wip?.untracked == 2)
    #expect(data.rows[1].badges[0].label == "main")
    #expect(data.headHash == "h1")
  }

  @Test func aRepositoryWithoutCommitsStillGetsItsUncommittedRow() {
    let unborn = RefsData(branches: [], remotes: [], remoteNames: [], tags: [], stashes: [], head: HeadInfo(name: "main", hash: nil))
    func rows(_ wip: WipSummary?) -> GraphData { buildGraphRows(RowsInput(commits: [], refs: unborn, wip: wip, hasMore: false, showTags: true, showStashes: true, avatarKey: { _ in "" })) }
    let data = rows(WipSummary(staged: 0, changed: 0, untracked: 1))
    #expect(data.rows.count == 1)
    #expect(data.rows[0].parents.isEmpty)
    #expect(data.rows[0].lane.column == 0)
    #expect(rows(nil).rows.isEmpty)
  }

  @Test func graphRowsCarryTheAvatarKeyOfTheAuthorAndNoneForTheUncommittedRow() {
    let data = buildGraphRows(RowsInput(commits: [commit("h1", [], "Only", email: "Ada@Example.com")], refs: refs, wip: WipSummary(staged: 1, changed: 0, untracked: 0), hasMore: false, showTags: true, showStashes: true, avatarKey: { "key:\($0)" }))
    #expect(data.rows[0].avatar == "")
    #expect(data.rows[1].avatar == "key:Ada@Example.com")
  }
}
