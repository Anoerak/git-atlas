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
  @AppStorage(StoreKey.flatBranches, store: AppDefaults.store) private var flat = false
  // The folders the user closed, one "repository|section/folder" a line; the rest are open.
  @AppStorage("navClosedFolders", store: AppDefaults.store) private var closedFolders = ""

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
        refRows(listed, scope: "branches", depth: 0)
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
            refRows(refs.remotes.filter { $0.remote == name }, scope: "remotes/\(name)", depth: 1)
          }
        }
      }
      if !refs.tags.isEmpty {
        Section("Tags", isExpanded: $tagsOpen) {
          refRows(refs.tags, scope: "tags", depth: 0)
        }
      }
      if !refs.stashes.isEmpty {
        Section("Stashes", isExpanded: $stashesOpen) {
          ForEach(refs.stashes, id: \.ref) { StashRow(repo: repo, stash: $0) }
        }
      }
    }
  }

  // The refs of one section, as folders of their names cut at the slashes, or as one list.
  @ViewBuilder private func refRows(_ records: [RefRecord], scope: String, depth: Int) -> some View {
    if flat {
      ForEach(records, id: \.fullName) { RefRow(repo: repo, record: $0, label: shortName($0), depth: depth) }
    } else {
      let prefix = "\(repo.path)|\(scope)/"
      let closed = Set(closedFolders.split(separator: "\n").filter { $0.hasPrefix(prefix) }.map { String($0.dropFirst(prefix.count)) })
      let names = records.map(shortName)
      ForEach(refTree(names, closed: closed)) { line in
        switch line.item {
        case .folder(let path, let count):
          let current = zip(records, names).contains { $0.0.current && $0.1.hasPrefix("\(path)/") }
          FolderRefRow(name: line.label, count: count, open: !closed.contains(path), current: current, depth: depth + line.depth) { toggleFolder(prefix + path) }
        case .name(let index):
          RefRow(repo: repo, record: records[index], label: line.label, depth: depth + line.depth)
        }
      }
    }
  }

  // A remote branch is listed under its remote, so its name starts after it.
  private func shortName(_ record: RefRecord) -> String {
    guard record.kind == .remote, let remote = record.remote, record.name.hasPrefix("\(remote)/") else { return record.name }
    return String(record.name.dropFirst(remote.count + 1))
  }

  private func toggleFolder(_ key: String) {
    var keys = Set(closedFolders.split(separator: "\n").map(String.init))
    if keys.remove(key) == nil { keys.insert(key) }
    closedFolders = keys.sorted().joined(separator: "\n")
  }

  // Leaves the merged branches out of this list; the graph keeps them.
  private func mergedSwitch(_ count: Int, base: String) -> some View {
    let help = hideMerged ? String(localized: "Show the \(count) branches merged into \(base)") : String(localized: "Hide the \(count) branches merged into \(base)")
    return Button { hideMerged.toggle() } label: { Image(systemName: hideMerged ? "eye.slash" : "eye") }
      .buttonStyle(.borderless).help(help).accessibilityLabel(help)
  }
}

private struct RefRow: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let record: RefRecord
  let label: String
  let depth: Int
  @State private var hovering = false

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
    .padding(.leading, CGFloat(depth) * 14)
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

// A folder of branch names: a click opens or closes it. The one that holds the checked out branch carries the accent.
private struct FolderRefRow: View {
  let name: String
  let count: Int
  let open: Bool
  let current: Bool
  let depth: Int
  let toggle: () -> Void

  var body: some View {
    Button(action: toggle) {
      HStack(spacing: 6) {
        Image(systemName: open ? "chevron.down" : "chevron.right").font(.system(size: 9, weight: .semibold)).frame(width: 10)
        Image(systemName: "folder").foregroundStyle(current ? Theme.accent : Theme.secondary)
        Text(name).lineLimit(1).truncationMode(.middle)
        Spacer(minLength: 4)
        if !open { Text("\(count)").foregroundStyle(Theme.faint) }
      }
      .font(.system(size: 12.5, weight: current ? .semibold : .regular))
      .padding(.leading, CGFloat(depth) * 14)
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .accessibilityLabel(open ? "Folder \(name), names: \(count), open" : "Folder \(name), names: \(count), closed")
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
