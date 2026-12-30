import GitAtlasKit
import SwiftUI

// Under the Git section of the sidebar: the branches, remotes, tags and stashes of the open repository. A click shows the commit in the
// graph, a hover raises the branch card, a right click opens the same menu as the badge in the graph.
struct SidebarRefs: View {
  let repo: RepoModel
  @AppStorage("navPinned", store: AppDefaults.store) private var pinnedOpen = true
  @AppStorage("navBranches", store: AppDefaults.store) private var branchesOpen = true
  @AppStorage("navRemotes", store: AppDefaults.store) private var remotesOpen = true
  @AppStorage("navTags", store: AppDefaults.store) private var tagsOpen = false
  @AppStorage("navStashes", store: AppDefaults.store) private var stashesOpen = true
  @AppStorage("navHideMerged", store: AppDefaults.store) private var hideMerged = false

  var body: some View {
    if !repo.pins.isEmpty {
      Section("Pinned", isExpanded: $pinnedOpen) {
        ForEach(repo.pins) { PinRow(repo: repo, pin: $0) }
      }
    }
    if let refs = repo.refs {
      // The checked out branch is never marked as merged, so it is never left out.
      let merged = refs.branches.filter(\.merged).count
      let listed = refs.branches.filter { !(hideMerged && $0.merged) }.sorted { $0.current && !$1.current }
      Section(isExpanded: $branchesOpen) {
        ForEach(listed, id: \.fullName) { RefRow(repo: repo, record: $0, nested: false) }
      } header: {
        HStack {
          Text("Branches")
          if listed.count < refs.branches.count { Text("\(listed.count) of \(refs.branches.count)").foregroundStyle(Theme.faint) }
          Spacer()
          if merged > 0 { mergedSwitch(merged, base: refs.mergedBase ?? "main") }
          Button { Task { await repo.createBranch(from: "HEAD") } } label: { Image(systemName: "plus") }.accessibilityLabel("New branch")
            .buttonStyle(.borderless).help("New branch from HEAD").accessibilityLabel("New branch from HEAD")
            .padding(.trailing, 18)
        }
      }
      if !refs.remoteNames.isEmpty {
        Section("Remotes", isExpanded: $remotesOpen) {
          ForEach(refs.remoteNames, id: \.self) { name in
            HStack(spacing: 6) {
              Image(systemName: "cloud").frame(width: 16)
              Text(name)
            }
            .font(.system(size: 12.5)).foregroundStyle(Theme.secondary)
            ForEach(refs.remotes.filter { $0.remote == name }, id: \.fullName) { RefRow(repo: repo, record: $0, nested: true) }
          }
        }
      }
      if !refs.tags.isEmpty {
        Section("Tags", isExpanded: $tagsOpen) {
          ForEach(refs.tags, id: \.fullName) { RefRow(repo: repo, record: $0, nested: false) }
        }
      }
      if !refs.stashes.isEmpty {
        Section("Stashes", isExpanded: $stashesOpen) {
          ForEach(refs.stashes, id: \.ref) { StashRow(repo: repo, stash: $0) }
        }
      }
    }
  }

  // Leaves the merged branches out of this list; the graph keeps them.
  private func mergedSwitch(_ count: Int, base: String) -> some View {
    let what = "\(count) \(count == 1 ? "branch" : "branches") merged into \(base)"
    let help = hideMerged ? "Show the \(what)" : "Hide the \(what)"
    return Button { hideMerged.toggle() } label: { Image(systemName: hideMerged ? "eye.slash" : "eye") }
      .buttonStyle(.borderless).help(help).accessibilityLabel(help)
  }
}

private struct RefRow: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let record: RefRecord
  let nested: Bool
  @State private var hovering = false

  private var label: String {
    guard nested, let remote = record.remote, record.name.hasPrefix("\(remote)/") else { return record.name }
    return String(record.name.dropFirst(remote.count + 1))
  }

  // GITATLAS_BRANCH_CARD=<branch name> raises that branch's card without a hover, to capture it.
  private var forcedCard: Bool {
    #if DEBUG
    ProcessInfo.processInfo.environment["GITATLAS_BRANCH_CARD"] == record.name
    #else
    false
    #endif
  }

  private var icon: String {
    switch record.kind {
    case .remote: "cloud"
    case .tag: "tag"
    case .branch: "arrow.triangle.branch"
    }
  }

  private var badge: RefBadge {
    switch record.kind {
    case .tag: RefBadge(label: record.name, kind: .tag, both: false, remote: nil)
    case .remote: RefBadge(label: record.name, kind: .remote, both: false, remote: record.remote)
    case .branch: RefBadge(label: record.name, kind: record.current ? .head : .local, both: false, remote: record.remote)
    }
  }

  private var hideable: Bool { record.kind != .tag }
  private var visible: Bool { isBranchVisible(repo.filter.branches, record.name) }

  var body: some View {
    HStack(spacing: 6) {
      Image(systemName: icon).foregroundStyle(record.current ? Theme.accent : Theme.secondary).frame(width: 16)
      MarqueeText(text: label)
      Spacer(minLength: 4)
      if hideable && (hovering || !visible) {
        Button { Task { await repo.toggleVisibility(record.name) } } label: { Image(systemName: visible ? "eye" : "eye.slash") }.accessibilityLabel(visible ? "Hide the branch from the graph" : "Show the branch in the graph")
          .buttonStyle(.borderless).foregroundStyle(Theme.muted)
          .help(visible ? "Hide this branch from the graph" : "Show this branch in the graph")
          .accessibilityLabel(visible ? "Hide \(record.name) from the graph" : "Show \(record.name) in the graph")
      }
      if record.kind == .branch {
        if record.ahead > 0 { Text("↑\(record.ahead)").foregroundStyle(Theme.passing) }
        if record.behind > 0 { Text("↓\(record.behind)").foregroundStyle(Theme.running) }
        if record.merged && !record.current { Text("merged").foregroundStyle(Theme.merged) }
      }
    }
    .font(.system(size: 12.5, weight: record.current ? .semibold : .regular))
    .padding(.leading, nested ? 14 : 0)
    .opacity(visible ? 1 : 0.5)
    .contentShape(Rectangle())
    .onHover { hovering = $0 }
    .onTapGesture { app.show(hash: record.hash, in: repo) }
    .hoverCard(active: record.kind != .tag, show: forcedCard, sideways: true) { BranchCardView(repo: repo, name: record.name) }
    .contextMenu { BadgeMenu(repo: repo, badge: badge) }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isButton)
  }
}

// A commit set aside: its subject and, under it, the note.
private struct PinRow: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let pin: Pin

  var body: some View {
    HStack(alignment: .top, spacing: 6) {
      Image(systemName: "pin.fill").foregroundStyle(Theme.accent).frame(width: 16).padding(.top, 2)
      VStack(alignment: .leading, spacing: 1) {
        Text(pin.subject.isEmpty ? String(pin.hash.prefix(7)) : pin.subject).lineLimit(1).truncationMode(.tail)
        if !pin.note.isEmpty { Text(pin.note).font(.system(size: 11)).foregroundStyle(Theme.muted).lineLimit(2) }
      }
      Spacer(minLength: 0)
    }
    .font(.system(size: 12.5))
    .contentShape(Rectangle())
    .onTapGesture { app.show(hash: pin.hash, in: repo) }
    .help(pin.note.isEmpty ? pin.subject : "\(pin.subject)\n\(pin.note)")
    .contextMenu {
      Button("Edit Note…") { Task { await repo.editPinNote(pin.hash) } }
      Button("Unpin Commit") { Task { await repo.setPinned(pin.hash, subject: pin.subject, pinned: false) } }
    }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isButton)
  }
}

private struct StashRow: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let stash: StashRecord

  private var label: String { stash.message.replacingOccurrences(of: "^(WIP )?on [^:]+: ", with: "", options: [.regularExpression, .caseInsensitive]) }

  var body: some View {
    HStack(spacing: 6) {
      Image(systemName: "archivebox").foregroundStyle(Theme.secondary).frame(width: 16)
      MarqueeText(text: label)
      Spacer(minLength: 4)
      Text(stash.ref).foregroundStyle(Theme.faint)
    }
    .font(.system(size: 12.5))
    .contentShape(Rectangle())
    .onTapGesture { app.show(hash: stash.base, in: repo) }
    .contextMenu { BadgeMenu(repo: repo, badge: RefBadge(label: stash.ref, kind: .stash, both: false, remote: nil)) }
    .help(stash.ref)
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isButton)
  }
}

extension AppModel {
  // Opens the graph of a repository on a commit.
  func show(hash: String, in repo: RepoModel) {
    selectedPath = repo.path
    place = .git
    section = .graph
    Task { await repo.reveal(hash) }
  }
}
