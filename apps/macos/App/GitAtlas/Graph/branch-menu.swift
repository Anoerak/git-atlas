import GitAtlasKit
import SwiftUI

// The Branches chip: all branches, or the ones ticked.
struct BranchMenu: View {
  let repo: RepoModel

  private var picked: [String] {
    if case .only(let names) = repo.filter.branches { return names }
    return []
  }

  private var total: Int { (repo.refs?.branches.count ?? 0) + (repo.refs?.remotes.count ?? 0) }

  // Short enough for the toolbar: the eye in the side panel makes "most of them" the usual state.
  private var value: String {
    switch picked.count {
    case 0: String(localized: "branches.all", defaultValue: "All")
    case 1: middleCut(picked[0], 20)
    default: String(localized: "\(picked.count) of \(total)")
    }
  }

  var body: some View {
    Menu {
      Button("All branches") { change(.all) }
      if let refs = repo.refs {
        Divider()
        ForEach(refs.branches, id: \.name) { ref in toggle(ref.name) }
        if !refs.remotes.isEmpty {
          Divider()
          ForEach(refs.remotes, id: \.name) { ref in toggle(ref.name) }
        }
      }
    } label: {
      Label("Branches: \(value)", systemImage: "arrow.triangle.branch").labelStyle(.titleAndIcon)
    }
    .fixedSize()
  }

  private func toggle(_ name: String) -> some View {
    Toggle(name, isOn: Binding(get: { picked.contains(name) }, set: { on in
      let next = on ? picked + [name] : picked.filter { $0 != name }
      change(next.isEmpty ? .all : .only(next))
    }))
  }

  private func change(_ branches: BranchFilter) {
    var next = repo.filter
    next.branches = branches
    Task { await repo.setFilter(next) }
  }
}
