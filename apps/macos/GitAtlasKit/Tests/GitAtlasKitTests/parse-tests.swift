import Testing
@testable import GitAtlasKit

private let f = "\u{1f}"
private let h1 = String(repeating: "a", count: 40)
private let h2 = String(repeating: "b", count: 40)
private let h3 = String(repeating: "c", count: 40)

struct ParseTests {
  @Test func logRecordsAreSplitOnNulAndParentsOnSpaces() {
    let output = ["\(h1)\(f)\(h2) \(h3)\(f)Ada Lovelace\(f)ada@example.com\(f)1700000000\(f)Merge feature", "\(h2)\(f)\(f)Grace\(f)g@example.com\(f)1690000000\(f)Root commit", ""].joined(separator: "\0")
    let commits = parseLog(output)
    #expect(commits.count == 2)
    #expect(commits[0].parents == [h2, h3])
    #expect(commits[0].authorTime == 1_700_000_000)
    #expect(commits[1].parents.isEmpty)
    #expect(commits[1].subject == "Root commit")
  }

  @Test func aSubjectWithAnEqualsSignOrTabSurvives() {
    #expect(parseLog("\(h1)\(f)\(f)A\(f)a@b\(f)5\(f)fix: a=b\tc\0")[0].subject == "fix: a=b\tc")
  }

  @Test func refsAreToldApartByNamespaceAndAnnotatedTagsUseThePeeledCommit() {
    let lines = [
      ["refs/heads/main", h1, "", "refs/remotes/origin/main", "*", "[ahead 2, behind 1]"],
      ["refs/heads/topic", h2, "", "", " ", ""],
      ["refs/remotes/origin/main", h1, "", "", " ", ""],
      ["refs/remotes/origin/HEAD", h1, "", "", " ", ""],
      ["refs/remotes/up/stream/feature", h2, "", "", " ", ""],
      ["refs/tags/v1", h3, h1, "", " ", ""],
      ["refs/tags/light", h2, "", "", " ", ""],
    ].map { $0.joined(separator: f) }
    let refs = parseRefs(lines.joined(separator: "\n"), remoteNames: ["origin", "up", "up/stream"])
    func named(_ name: String) -> RefRecord { refs.first { $0.name == name }! }
    #expect(named("main").current)
    #expect(named("main").upstream == "origin/main")
    #expect(named("main").ahead == 2)
    #expect(named("main").behind == 1)
    #expect(!refs.contains { $0.name == "origin/HEAD" })
    #expect(named("v1").hash == h1)
    #expect(named("light").hash == h2)
    #expect(named("up/stream/feature").remote == "up/stream")
  }

  @Test func upstreamTrackingTextIsReadInEitherOrder() {
    #expect(parseTrack("[ahead 3]") == (3, 0))
    #expect(parseTrack("[behind 4]") == (0, 4))
    #expect(parseTrack("[ahead 1, behind 2]") == (1, 2))
    #expect(parseTrack("[gone]") == (0, 0))
  }

  @Test func stashListGivesTheBaseCommitAndMessage() {
    let stash = parseStashes("\(h1)\(f)\(h2) \(h3)\(f)stash@{0}\(f)WIP on main: abc subject\(f)1700000000")[0]
    #expect(stash.base == h2)
    #expect(stash.ref == "stash@{0}")
    #expect(stash.message == "WIP on main: abc subject")
  }

  @Test func porcelainV2StatusSeparatesStagedUnstagedRenamedConflictedAndUntracked() {
    let output = [
      "# branch.oid \(h1)", "# branch.head main", "# branch.upstream origin/main", "# branch.ab +2 -1",
      "1 .M N... 100644 100644 100644 h1 h2 src/a.ts",
      "1 M. N... 100644 100644 100644 h1 h2 src/with space.ts",
      "1 MM N... 100644 100644 100644 h1 h2 both.ts",
      "2 R. N... 100644 100644 100644 h1 h2 R100 new/name.ts", "old/name.ts",
      "u UU N... 100644 100644 100644 100644 h1 h2 h3 conflicted.ts",
      "? untracked file.txt", "",
    ].joined(separator: "\0")
    let status = parseStatus(output)
    #expect(status.branch == "main")
    #expect(status.upstream == "origin/main")
    #expect(status.ahead == 2)
    #expect(status.behind == 1)
    #expect(status.staged.map(\.path) == ["src/with space.ts", "both.ts", "new/name.ts"])
    #expect(status.changed.map(\.path) == ["src/a.ts", "both.ts"])
    #expect(status.staged[2].oldPath == "old/name.ts")
    #expect(status.staged[2].status == .R)
    #expect(status.conflicted.map(\.path) == ["conflicted.ts"])
    #expect(status.untracked.map(\.path) == ["untracked file.txt"])
  }

  @Test func aDetachedHeadAndAnUnbornBranchHaveNoBranchNameOrHash() {
    #expect(parseStatus("# branch.oid (initial)\0# branch.head (detached)\0").branch == nil)
    #expect(parseStatus("# branch.oid (initial)\0# branch.head main\0").headHash == nil)
  }

  @Test func numstatHandlesPlainBinaryAndRenamedFiles() {
    let stats = parseNumstat(["3\t1\tsrc/a.ts", "-\t-\timg.png", "4\t0\t", "old.ts", "new.ts", ""].joined(separator: "\0"))
    #expect(stats["src/a.ts"] == LineStat(additions: 3, deletions: 1))
    #expect(stats["img.png"] == LineStat(additions: nil, deletions: nil))
    #expect(stats["new.ts"] == LineStat(additions: 4, deletions: 0))
  }

  @Test func theAvatarKeyIsTheSha256OfTheLowerCasedAddress() {
    #expect(avatarKey("  Ada@Example.com ") == "b5fc85e55755f9e0d030a10ab4429b6b2944855f9a0d60077fe832becbc41d72")
    #expect(avatarKey("no address") == "")
    #expect(avatarKey(" 49699333+Dependabot[bot]@users.noreply.GitHub.com ") == "github:49699333")
    // No number, not GitHub's address, or not a number: the hash, as for any other address.
    for other in ["ada@users.noreply.github.com", "1+ada@users.noreply.example.com", "a1+ada@users.noreply.github.com",
                  "+ada@users.noreply.github.com", "12+ada@users.noreply.github.com.example"] {
      #expect(avatarKey(other).count == 64, "\(other)")
    }
  }

  @Test func logArgumentsAskForOneCommitMoreAndNeverAll() {
    let args = buildLogArgs(GraphFilter(), limit: 50)
    #expect(args.contains("--max-count=51"))
    #expect(args.contains("--branches") && args.contains("--remotes") && args.contains("--tags") && !args.contains("--all"))
    #expect(buildLogArgs(GraphFilter(branches: .only([]), firstParent: true), limit: 5).suffix(3) == ["--first-parent", "HEAD", "--"])
  }
}
