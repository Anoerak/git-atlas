import GitAtlasKit
import SwiftUI

// Working changes on the left, the commit box on the right: the same model and the same actions as the Changes view in the window.
struct NotchChangesTab: View {
  @Bindable var repo: RepoModel
  let controller: NotchController
  @Environment(AppModel.self) private var app

  var body: some View {
    HStack(spacing: 0) {
      list.frame(maxWidth: .infinity, maxHeight: .infinity)
      Theme.ink(0.08).frame(width: 1)
      NotchCommitBox(repo: repo).frame(width: 292).frame(maxHeight: .infinity, alignment: .top)
    }
  }

  private var list: some View {
    ScrollView {
      LazyVStack(spacing: 0) {
        if let status = repo.status {
          group(.conflicted, status.conflicted)
          group(.staged, status.staged)
          group(.changed, status.changed)
          group(.untracked, status.untracked)
        }
        if repo.status != nil, repo.changeCount == 0 {
          Text("Nothing to commit. The working tree is clean.").foregroundStyle(Theme.secondary).frame(maxWidth: .infinity).padding(.top, 60)
        }
      }
      .padding(.bottom, 8)
    }
    .scrollIndicators(.never)
  }

  @ViewBuilder private func group(_ kind: ChangeGroupKind, _ files: [FileChange]) -> some View {
    if !files.isEmpty {
      NotchColumnHeader(title: kind.rawValue, count: files.count) {
        if kind != .conflicted {
          Button { toggle(files, staged: kind == .staged) } label: { Label(kind == .staged ? "Unstage all" : "Stage all", systemImage: kind == .staged ? "minus" : "plus") }
            .buttonStyle(.plain).textCase(nil).foregroundStyle(Theme.secondary)
            .help("\(kind == .staged ? "Unstage" : "Stage") all \(files.count) files in this group")
        }
      }
      ForEach(files, id: \.path) { file in
        NotchChangeRow(file: file, staged: kind == .staged) { toggle([file], staged: kind == .staged) }
          .help(file.path)
          .contextMenu {
            if kind != .conflicted { Button(kind == .staged ? "Unstage" : "Stage") { toggle([file], staged: kind == .staged) } }
            Button("Show in Window") { show() }
            Divider()
            Button("Copy Path") { copyText(file.path) }
          }
      }
    }
  }

  private func show() {
    app.selectedPath = repo.path
    app.section = .changes
    app.place = .git
    controller.close()
    app.showWindow()
  }

  private func toggle(_ items: [FileChange], staged: Bool) {
    Task {
      if staged { await repo.unstage(items.flatMap { [$0.oldPath, $0.path].compactMap { $0 } }) } else { await repo.stage(items.map(\.path)) }
    }
  }
}

// A group or column heading: the small caps title, a count, and an action on the right.
struct NotchColumnHeader<Trailing: View>: View {
  let title: String
  var count: Int?
  @ViewBuilder let trailing: () -> Trailing

  var body: some View {
    HStack(spacing: 6) {
      Text(title)
      if let count { CountBadge(count: count) }
      Spacer(minLength: 8)
      trailing()
    }
    .font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(Theme.secondary)
    .padding(.horizontal, 12).frame(height: 30)
  }
}

// The button is always there: hover is not a given in a panel that is not the key window.
private struct NotchChangeRow: View {
  let file: FileChange
  let staged: Bool
  let toggle: () -> Void
  @State private var hovering = false

  var body: some View {
    HStack(spacing: 8) {
      FileLine(file: file, height: 30)
      Button(action: toggle) {
        Image(systemName: staged ? "minus" : "plus").font(.system(size: 10, weight: .bold)).frame(width: 22, height: 22)
          .glassEffect(.regular.interactive(), in: Circle())
      }
      .buttonStyle(.plain).help(staged ? "Unstage" : "Stage")
    }
    .padding(.horizontal, 12)
    .background(hovering ? Theme.hover : .clear)
    .contentShape(Rectangle())
    .onHover { hovering = $0 }
  }
}
