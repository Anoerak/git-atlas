import GitAtlasKit
import SwiftUI

// The right-click menu of a branch, tag or stash name beside a commit.
struct BadgeMenu: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let badge: RefBadge

  var body: some View {
    switch badge.kind {
    case .head, .local: local
    case .remote: remote
    case .tag: tag
    case .stash: stash
    }
  }

  private var current: String? { repo.headName }
  private var name: String { current ?? "HEAD" }
  private var copyName: some View {
    Group {
      Divider()
      Button("Copy Name") { repo.copy(badge.label) }
    }
  }

  @ViewBuilder private var compareItem: some View {
    Button("Compare with \(name)") { app.compare(badge.label, in: repo) }.disabled(current == nil || badge.label == current)
  }

  @ViewBuilder private var focusItem: some View {
    if repo.focusBadge == badge {
      Button("Clear Focus") { repo.clearFocus() }
    } else {
      Button("Focus on This Branch") { repo.focus(on: badge) }.disabled(!repo.canFocus(badge))
    }
  }

  @ViewBuilder private var notesItem: some View {
    Button("Release Notes since Here…") { Task { await repo.openNotes(from: badge.label) } }
  }

  @ViewBuilder private var local: some View {
    let isCurrent = badge.kind == .head
    Button("Checkout") { Task { await repo.checkout(badge.label, kind: .branch) } }.disabled(isCurrent)
    Button("Merge into \(name)…") { Task { await repo.merge(badge.label) } }.disabled(isCurrent || current == nil)
    Button("Rebase \(name) onto This…") { Task { await repo.rebase(onto: badge.label) } }.disabled(isCurrent || current == nil)
    Button("Interactive Rebase \(name) onto This…") { Task { await repo.openRebase(onto: badge.label) } }.disabled(isCurrent || current == nil)
    compareItem
    notesItem
    focusItem
    Button("Open a Pull Request…") { Task { await repo.openPull(from: badge.label, github: app.github) } }
    Divider()
    Button("Rename…") { Task { await repo.renameBranch(badge.label) } }
    Button("Delete Branch…", role: .destructive) { Task { await repo.deleteBranch(badge.label) } }.disabled(isCurrent)
    copyName
  }

  @ViewBuilder private var remote: some View {
    Button("Checkout as Local Branch") { Task { await repo.checkout(badge.label, kind: .remote) } }
    Button("Merge into \(name)…") { Task { await repo.merge(badge.label) } }.disabled(current == nil)
    compareItem
    notesItem
    focusItem
    if let remote = badge.remote {
      Divider()
      Button("Delete Remote Branch…", role: .destructive) { Task { await repo.deleteRemoteBranch(remote: remote, name: badge.label) } }
    }
    copyName
  }

  @ViewBuilder private var tag: some View {
    Button("Checkout (Detached)") { Task { await repo.checkout(badge.label, kind: .tag) } }
    notesItem
    Button("Push Tag") { Task { await repo.pushTag(badge.label) } }
    Divider()
    Button("Delete Tag…", role: .destructive) { Task { await repo.deleteTag(badge.label) } }
    copyName
  }

  @ViewBuilder private var stash: some View {
    Button("Apply Stash") { Task { await repo.applyStash(badge.label) } }
    Button("Pop Stash") { Task { await repo.popStash(badge.label) } }
    Divider()
    Button("Drop Stash…", role: .destructive) { Task { await repo.dropStash(badge.label) } }
  }
}
