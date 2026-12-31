import GitAtlasKit
import SwiftUI

// The diff of one file under the graph or the changes: what the file is and where it comes from, then its hunks.
struct DiffPanel: View {
  let repo: RepoModel
  @AppStorage(StoreKey.diffMode, store: AppDefaults.store) private var standard = DiffMode.inline.rawValue
  // The header's switch changes this view only; the layout a diff opens in is chosen in Settings.
  @State private var chosen: DiffMode?

  private var mode: DiffMode { chosen ?? DiffMode(rawValue: standard) ?? .inline }

  var body: some View {
    VStack(spacing: 0) {
      if let target = repo.diffTarget { DiffHeader(repo: repo, target: target, diff: repo.diff, mode: Binding(get: { mode }, set: { chosen = $0 })) }
      Divider()
      content
    }
    .background(Theme.field)
    .onChange(of: repo.diffTarget) { chosen = nil }
  }

  @ViewBuilder
  private var content: some View {
    if let failure = repo.diffFailure {
      PanelMessage(text: failure)
    } else if let diff = repo.diff {
      if diff.hunks.isEmpty { PanelMessage(text: diff.note ?? String(localized: "No differences")) } else { DiffBody(diff: diff, mode: mode) }
    } else {
      PanelMessage(text: String(localized: "Reading the diff…"))
    }
  }
}

struct PanelMessage: View {
  let text: String

  var body: some View {
    Text(text).foregroundStyle(Theme.muted).frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}

private struct DiffHeader: View {
  let repo: RepoModel
  let target: DiffTarget
  let diff: FileDiff?
  @Binding var mode: DiffMode

  private var file: FileChange { target.file }
  private var name: String { file.path.split(separator: "/").last.map(String.init) ?? file.path }
  private var folder: String { file.path.contains("/") ? String(file.path.dropLast(name.count)) : "" }

  var body: some View {
    HStack(spacing: 8) {
      StatusChip(status: file.status)
      Text(name).fontWeight(.semibold).foregroundStyle(Theme.strong).lineLimit(1)
      if let old = file.oldPath { Text("from \(old)").foregroundStyle(Theme.faint).lineLimit(1).truncationMode(.head) }
      else if !folder.isEmpty { Text(folder).foregroundStyle(Theme.faint).lineLimit(1).truncationMode(.head) }
      Text(origin).font(.system(size: 11)).foregroundStyle(Theme.dim).padding(.horizontal, 7).padding(.vertical, 2).background(Theme.chip, in: Capsule())
      if let diff { LineStats(additions: diff.additions, deletions: diff.deletions) }
      Spacer(minLength: 8)
      LayoutPicker(mode: $mode)
      Button(action: openInEditor) { Image(systemName: "arrow.up.forward.app") }.help("Open the file in VS Code").accessibilityLabel("Open the file in VS Code")
      Button(action: copyPath) { Image(systemName: "doc.on.doc") }.help("Copy the path").accessibilityLabel("Copy the path")
      Button(action: repo.closeDiff) { Image(systemName: "xmark") }.help("Close the diff").accessibilityLabel("Close the diff").keyboardShortcut(.escape, modifiers: [])
    }
    .buttonStyle(.plain).foregroundStyle(Theme.dim)
    .font(.system(size: 12))
    .padding(.horizontal, 12).frame(height: 32)
    .background(Theme.bar)
  }

  private var origin: String {
    switch target {
    case .commit(let hash, let parent, _): parent == nil ? String(localized: "\(shortHash(hash)), first commit") : String(localized: "\(shortHash(hash)) against its parent")
    case .staged: String(localized: "Staged")
    case .unstaged: String(localized: "Working tree")
    case .untracked: String(localized: "Untracked")
    case .conflicted: String(localized: "Conflict")
    case .compare(let base, let target, let mode, _): mode == .workingTree ? String(localized: "\(base) against the working tree") : mode == .mergeBase ? String(localized: "\(target) since it split from \(base)") : String(localized: "\(target) against \(base)")
    }
  }

  private func openInEditor() {
    let path = repo.path + "/" + file.path
    if let encoded = path.addingPathComponentEncoding, let url = URL(string: "vscode://file" + encoded) { NSWorkspace.shared.open(url) }
  }

  private func copyPath() {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(file.path, forType: .string)
  }
}

private extension String {
  var addingPathComponentEncoding: String? { addingPercentEncoding(withAllowedCharacters: .urlPathAllowed) }
}

struct DiffBody: View {
  let diff: FileDiff
  let mode: DiffMode

  var body: some View {
    ScrollView {
      LazyVStack(alignment: .leading, spacing: 0) {
        ForEach(rows(diff, mode: mode)) { row in
          if let hunk = row.hunk { HunkHeaderRow(hunk: hunk) }
          else if let line = row.line { DiffLineRow(line: line) }
          else if let pair = row.split { SplitLineRow(row: pair) }
        }
        if diff.truncated {
          Text("The file has more lines than the panel shows. Open it in VS Code for the rest.").foregroundStyle(Theme.muted).padding(12)
        }
      }
    }
    .modifier(DiffColorsProvider())
  }
}
