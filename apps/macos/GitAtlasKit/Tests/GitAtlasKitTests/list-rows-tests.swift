import Foundation
import Testing
@testable import GitAtlasKit

private let noon = Calendar.current.date(from: DateComponents(year: 2026, month: 12, day: 16, hour: 12))!

@Suite("Graph list: date headings match the extension", .callsNode, .enabled(if: ExtensionDump.available, "needs node and the extension"))
struct BucketParityTests {
  @Test func headings() throws {
    let now = noon.timeIntervalSince1970
    let offsets: [Double] = [-3600, 0, 600, 86_400 * 0.5, 86_400, 86_400 * 1.4, 86_400 * 3, 86_400 * 6.9, 86_400 * 7, 86_400 * 12, 86_400 * 16, 86_400 * 17, 86_400 * 45, 86_400 * 200, 86_400 * 400, 86_400 * 800]
    for offset in offsets {
      let epoch = Int(now - offset)
      let theirs = try #require(extensionCall("core/graph/buckets.ts", "bucketOf", [epoch, Int(now * 1000), "en-US"]) as? [String: Any])
      let mine = bucketOf(epoch, now: noon, locale: Locale(identifier: "en-US"))
      #expect(mine.rank == theirs["rank"] as? Int, "rank at \(offset)")
      #expect(mine.label == theirs["label"] as? String, "label at \(offset)")
    }
  }
}

// n commits in a line on main, a second apart in the order given by `times` (newest last).
private func line(_ times: [Int]) async throws -> (FixtureRepo, [GraphRow]) {
  let r = try await FixtureRepo(initialise: true)
  try await r.commit("root", file: "a.txt", text: "a\n")
  var stream = ""
  for (i, time) in times.enumerated() {
    let message = "plain \(i)"
    stream += "commit refs/heads/main\nauthor Ada Lovelace <ada@example.com> \(time) +0000\ncommitter Ada Lovelace <ada@example.com> \(time) +0000\ndata \(message.utf8.count)\n\(message)\n"
    if i == 0 { stream += "from refs/heads/main^0\n" }
    stream += "\n"
  }
  _ = try await r.git.run(["fast-import", "--quiet"], stdin: stream)
  try await r.sh("reset", "-q", "--hard")
  let graph = try await readGraph(r.git, filter: GraphFilter(), limit: 100)
  return (r, graph.rows.filter { $0.wip == nil })
}

private func shape(_ rows: [ListRow]) -> String {
  rows.map { row in
    switch row {
    case .commit(let r): "c:\(r.subject)"
    case .run(_, let rs): "run:\(rs.count)"
    case .sep(let label, let count, _): "sep:\(label):\(count)"
    }
  }.joined(separator: " ")
}

@Suite("Graph list: folding runs and date headings")
struct ListRowsTests {
  private let epoch = Int(noon.timeIntervalSince1970)

  @Test func plainCommitsFoldIntoOneRunButTheTipAndTheRootStay() async throws {
    let (r, rows) = try await line((0..<10).map { epoch - 86_400 * 3 + $0 * 60 })
    let head = rows.first!.hash
    let context = ListContext(now: noon, headHash: head)
    let list = buildListRows(rows, view: ViewOptions(collapseRuns: true, runLength: 3), context: context)
    #expect(shape(list) == "c:plain 9 run:9 c:root")
    // A longer threshold leaves them alone.
    #expect(shape(buildListRows(rows, view: ViewOptions(collapseRuns: true, runLength: 10), context: context)).hasPrefix("c:plain 9 c:plain 8"))
    // Off: nothing folds.
    #expect(buildListRows(rows, view: ViewOptions(), context: context).count == rows.count)
    _ = r
  }

  @Test func theSelectedPinnedAndOpenedCommitsBreakOrOpenARun() async throws {
    let (_, rows) = try await line((0..<12).map { epoch - 86_400 * 3 + $0 * 60 })
    let view = ViewOptions(collapseRuns: true, runLength: 3)
    let middle = rows[6].hash
    #expect(shape(buildListRows(rows, view: view, context: ListContext(now: noon, selected: middle))) == "c:plain 11 run:5 c:plain 5 run:5 c:root")
    #expect(shape(buildListRows(rows, view: view, context: ListContext(now: noon, pinned: [middle]))) == "c:plain 11 run:5 c:plain 5 run:5 c:root")
    let firstOfRun = rows[1].hash
    #expect(shape(buildListRows(rows, view: view, context: ListContext(now: noon, expanded: [firstOfRun]))).hasPrefix("c:plain 11 c:plain 10 c:plain 9"))
  }

  @Test func headingsGroupByDayAndCountTheCommitsUnderThem() async throws {
    let times = [epoch - 86_400 * 40, epoch - 86_400 * 40 + 60, epoch - 86_400 * 3, epoch - 86_400, epoch - 600]
    let (_, rows) = try await line(times)
    let list = buildListRows(rows, view: ViewOptions(separators: true), context: ListContext(now: noon))
    // Newest first: today, yesterday, last 7 days, then November with the older two and the root commit's own date.
    #expect(shape(list).hasPrefix("sep:Today:1 c:plain 4 sep:Yesterday:1 c:plain 3 sep:Last 7 days:1 c:plain 2 sep:"))
    #expect(list.compactMap { if case .sep(_, let n, _) = $0 { n } else { nil } }.reduce(0, +) == rows.count)
  }

  @Test func foldingDoesNotCrossAHeading() async throws {
    // The tip stays out of a run: three plain commits this week, four from the week before (another heading).
    let times = (0..<4).map { epoch - 86_400 * 3 + $0 * 60 } + (0..<4).map { epoch - 86_400 * 10 + $0 * 60 }
    let (_, rows) = try await line(times.sorted())
    let list = buildListRows(rows, view: ViewOptions(collapseRuns: true, runLength: 3, separators: true), context: ListContext(now: noon))
    #expect(list.filter { if case .run = $0 { true } else { false } }.count == 2)
  }
}
