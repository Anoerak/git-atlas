import GitAtlasKit
import SwiftUI

// A folded run of plain commits: the lane runs straight through, one line says how many, a click opens it.
struct RunRowView: View {
  let repo: RepoModel
  let rows: [GraphRow]
  let id: String
  let laneCount: Int
  let geometry: LaneGeometry
  var focus: BranchFocus?

  private var stub: GraphRow { straightThrough(rows[0]) }
  // A run is dimmed while no commit in it belongs to the focused branch.
  private var faded: Bool { focus.map { focus in !rows.contains { focus.lights($0.hash) } } ?? false }

  var body: some View {
    Button { repo.expandedRuns.insert(id) } label: {
      HStack(spacing: 8) {
        LaneCell(row: stub, geometry: geometry, laneCount: laneCount, node: false, focus: focus?.lanes)
        HStack(spacing: 6) {
          Image(systemName: "chevron.right").font(.system(size: 9, weight: .bold))
          Text("\(rows.count) commits").font(Theme.small)
        }
        .foregroundStyle(Theme.secondary)
        .padding(.horizontal, 8).frame(height: 18).background(Theme.chipSoft, in: Capsule())
        Spacer(minLength: 0)
        // The newest commit's age, in the date column.
        Text(Format.age(rows.first?.authorTime ?? 0)).font(.system(size: 11.5)).foregroundStyle(Theme.ink(0.5)).frame(width: GraphColumns.date, alignment: .trailing)
      }
      .padding(.trailing, 12).frame(height: geometry.rowHeight).contentShape(Rectangle())
      .opacity(faded ? 0.4 : 1)
    }
    .buttonStyle(.plain)
    .help("Show these \(rows.count) commits")
    .accessibilityLabel("\(rows.count) plain commits, folded. Show them")
  }
}

// A date heading between rows: the lanes carry on through it.
struct SeparatorRowView: View {
  let label: String
  let count: Int
  let segments: [LaneSegment]
  let template: GraphRow
  let laneCount: Int
  let geometry: LaneGeometry
  var focus: BranchFocus?

  private var stub: GraphRow {
    var row = template
    row.lane.segments = segments
    row.badges = []
    row.wip = nil
    return row
  }

  var body: some View {
    HStack(spacing: 8) {
      LaneCell(row: stub, geometry: geometry, laneCount: laneCount, node: false, focus: focus?.lanes)
      Text(label).font(.system(size: 11, weight: .semibold)).tracking(0.5).textCase(.uppercase).foregroundStyle(Theme.muted)
      Text("\(count)").font(Theme.small).foregroundStyle(Theme.muted).padding(.horizontal, 6).background(Theme.chipSoft, in: Capsule())
      Spacer(minLength: 0)
    }
    .frame(height: 24)
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isHeader)
  }
}

// The lane of a plain commit as one line straight down its column, plus whatever passes by.
private func straightThrough(_ row: GraphRow) -> GraphRow {
  var out = row
  let column = row.lane.column
  let own = row.lane.segments.last { $0.kind == .out } ?? row.lane.segments.first { $0.kind != .through }
  var segments = row.lane.segments.filter { $0.kind == .through }
  if var line = own {
    line.kind = .through
    line.from = column
    line.to = column
    segments.append(line)
  }
  out.lane.segments = segments
  out.lane.merge = false
  out.badges = []
  out.wip = nil
  return out
}
