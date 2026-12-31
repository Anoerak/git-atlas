import Foundation

public enum HealthFilter: String, CaseIterable, Sendable {
  case all, merged, gone, stale, unmerged

  public var label: String {
    switch self {
    case .all: String(localized: "health.all", defaultValue: "All", bundle: .module)
    case .merged: String(localized: "Merged", bundle: .module)
    case .gone: String(localized: "Gone", bundle: .module)
    case .stale: String(localized: "Stale", bundle: .module)
    case .unmerged: String(localized: "Unmerged", bundle: .module)
    }
  }

  public var tip: String {
    switch self {
    case .all: String(localized: "Every branch", bundle: .module)
    case .merged: String(localized: "Every commit is already in the main branch", bundle: .module)
    case .gone: String(localized: "The remote branch it tracked was deleted, usually after a pull request was merged", bundle: .module)
    case .stale: String(localized: "No commit for \(staleDays) days", bundle: .module)
    case .unmerged: String(localized: "Has commits the main branch does not have", bundle: .module)
    }
  }
}

public func matchesFilter(_ branch: HealthBranch, _ filter: HealthFilter) -> Bool {
  switch filter {
  case .merged: branch.merged
  case .gone: branch.gone
  case .stale: branch.stale
  case .unmerged: !branch.merged
  case .all: true
  }
}

public func countFilters(_ branches: [HealthBranch]) -> [HealthFilter: Int] {
  Dictionary(uniqueKeysWithValues: HealthFilter.allCases.map { filter in (filter, branches.filter { matchesFilter($0, filter) }.count) })
}

public struct HealthView: Equatable, Sendable {
  public var kind: HealthKind
  public var filter: HealthFilter
  public var query: String

  public init(kind: HealthKind = .branch, filter: HealthFilter = .all, query: String = "") {
    (self.kind, self.filter, self.query) = (kind, filter, query)
  }
}

// The rows to show: oldest activity first, so the likely cleanups lead, and the branches that cannot be deleted last.
public func visibleBranches(_ branches: [HealthBranch], _ view: HealthView) -> [HealthBranch] {
  let query = view.query.trimmingCharacters(in: .whitespaces).lowercased()
  return branches
    .filter { $0.kind == view.kind && matchesFilter($0, view.filter) && (query.isEmpty || $0.name.lowercased().contains(query)) }
    .sorted { a, b in
      let (pa, pb) = (a.protectedReason != nil, b.protectedReason != nil)
      if pa != pb { return !pa }
      if a.time != b.time { return a.time < b.time }
      return a.name.localizedCompare(b.name) == .orderedAscending
    }
}

// The ticked branches that are in view: a tick on a row the filter hides does not delete it.
public func tickedBranches(_ branches: [HealthBranch], _ view: HealthView, selected: Set<String>) -> [HealthBranch] {
  visibleBranches(branches, view).filter { $0.isDeletable && selected.contains($0.fullName) }
}
