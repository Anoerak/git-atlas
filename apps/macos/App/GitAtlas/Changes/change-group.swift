import GitAtlasKit
import SwiftUI

struct ChangeGroupView: View {
  let kind: ChangeGroupKind
  let files: [FileChange]
  let repo: RepoModel
  @Binding var picked: Pick?
  @State private var open = true

  private var staged: Bool { kind == .staged }
  // A staged file is unstaged first and a conflict is resolved, so neither has a discard.
  private var discardable: Bool { kind == .changed || kind == .untracked }

  var body: some View {
    Section {
      if open {
        FileTreeList(
          files: files, scope: "\(kind)", rowHeight: 28,
          folderActions: { dir in folderActions(dir.fileIndexes.map { files[$0] }) },
          containsSelected: { dir in dir.fileIndexes.contains { picked == Pick(kind: kind, path: files[$0].path) } },
          onOpen: { file in
            picked = Pick(kind: kind, path: file.path)
            Task { await repo.showDiff(target(for: file)) }
          }
        ) { file, depth in
          ChangeRow(file: file, depth: depth, staged: staged, selected: picked == Pick(kind: kind, path: file.path), toggle: { toggle([file]) },
                    discard: discardable ? { discard([file]) } : nil)
            .onTapGesture {
              picked = Pick(kind: kind, path: file.path)
              Task { await repo.showDiff(target(for: file)) }
            }
        }
      }
    } header: {
      header
    }
  }

  private var header: some View {
    HStack(spacing: 6) {
      Button { open.toggle() } label: {
        HStack(spacing: 6) {
          Image(systemName: open ? "chevron.down" : "chevron.right").font(.system(size: 9, weight: .semibold)).frame(width: 12)
          Text(kind.title)
          CountBadge(count: files.count)
        }
      }.buttonStyle(.plain)
      Spacer()
      FileViewTools(lists: [ScopedFiles(scope: "\(kind)", files: files)])
      // Not offered for untracked files: a discard deletes those, so they are asked for one by one or by folder.
      if kind == .changed { headerButton(String(localized: "Discard all")) { discard(files) } }
      if kind != .conflicted { headerButton(staged ? String(localized: "Unstage all") : String(localized: "Stage all")) { toggle(files) } }
    }
    .font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(.secondary)
    .padding(.horizontal, 12).frame(height: 28)
    .background(Theme.bar)
  }

  private func target(for file: FileChange) -> DiffTarget {
    switch kind {
    case .conflicted: .conflicted(file)
    case .staged: .staged(file)
    case .changed: .unstaged(file)
    case .untracked: .untracked(file)
    }
  }

  private func headerButton(_ title: String, action: @escaping () -> Void) -> some View {
    Button(title, action: action).buttonStyle(.plain).font(.system(size: 11)).foregroundStyle(.secondary).textCase(nil)
  }

  private func folderActions(_ items: [FileChange]) -> [FolderAction] {
    let move = FolderAction(symbol: staged ? "minus" : "plus", help: staged ? String(localized: "Unstage folder") : String(localized: "Stage folder")) { toggle(items) }
    guard discardable else { return [move] }
    return [FolderAction(symbol: "arrow.uturn.backward", help: String(localized: "Discard changes in folder")) { discard(items) }, move]
  }

  private func toggle(_ items: [FileChange]) {
    Task {
      if staged { await repo.unstage(items.flatMap { [$0.oldPath, $0.path].compactMap { $0 } }) } else { await repo.stage(items.map(\.path)) }
    }
  }

  private func discard(_ items: [FileChange]) {
    Task { await repo.discard(items.map { DiscardTarget($0, untracked: kind == .untracked) }) }
  }
}

struct ChangeRow: View {
  let file: FileChange
  // Its depth in the folder tree, nil in the flat list.
  let depth: Int?
  let staged: Bool
  let selected: Bool
  let toggle: () -> Void
  // Nil where the file cannot be discarded.
  let discard: (() -> Void)?
  @State private var hovering = false

  var body: some View {
    HStack(spacing: 8) {
      FileLine(file: file, height: 28, showFolder: depth == nil)
      if let discard { button("arrow.uturn.backward", String(localized: "Discard changes"), action: discard) }
      button(staged ? "minus" : "plus", staged ? String(localized: "Unstage") : String(localized: "Stage"), action: toggle)
    }
    .padding(.leading, Indent.base + (depth.map { CGFloat($0) * Indent.step + Indent.chevron } ?? 0)).padding(.trailing, Indent.base)
    .background(selected ? Theme.rowSelected : (hovering ? Theme.hover : .clear), ignoresSafeAreaEdges: [])
    .overlay(alignment: .leading) { if selected { Theme.accent.frame(width: 2) } }
    .contentShape(Rectangle())
    .onHover { hovering = $0 }
    .contextMenu {
      Button(staged ? "Unstage" : "Stage", action: toggle)
      if let discard {
        Divider()
        Button("Discard Changes…", role: .destructive, action: discard)
      }
    }
  }

  private func button(_ symbol: String, _ help: String, action: @escaping () -> Void) -> some View {
    Button(action: action) {
      Image(systemName: symbol).font(.system(size: 10, weight: .bold)).frame(width: 22, height: 22)
        .glassEffect(.regular.interactive(), in: Circle())
    }
    .buttonStyle(.plain).help(help).accessibilityLabel(help)
    .opacity(hovering || selected ? 1 : 0)
  }
}

struct CountBadge: View {
  let count: Int

  var body: some View {
    Text("\(count)").font(.system(size: 10.5)).foregroundStyle(Theme.strong)
      .padding(.horizontal, 4).frame(minWidth: 17, minHeight: 16)
      .background(Theme.chip, in: Capsule())
  }
}
