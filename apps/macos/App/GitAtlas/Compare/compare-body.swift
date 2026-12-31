import GitAtlasKit
import SwiftUI

// The commits only one side has, then the files that differ.
struct CompareBody: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  let data: CompareData
  let conflicts: [String]

  var body: some View {
    ScrollView {
      LazyVStack(alignment: .leading, spacing: 0, pinnedViews: [.sectionHeaders]) {
        commits(String(localized: "Only on \(data.target)"), data.onlyInTarget, total: data.targetCount)
        commits(String(localized: "Only on \(data.base)"), data.onlyInBase, total: data.baseCount)
        Section { files } header: { header(String(localized: "Files changed"), detail: lineTotals) }
      }
    }
  }

  private var lineTotals: String { "\(Format.files(data.files.count)) · +\(data.additions) −\(data.deletions)" }

  @ViewBuilder
  private func commits(_ title: String, _ list: [CommitRecord], total: Int) -> some View {
    Section {
      if list.isEmpty {
        Text("Nothing").font(Theme.small).foregroundStyle(Theme.muted).padding(.horizontal, 14).padding(.vertical, 8)
      }
      ForEach(list, id: \.hash) { commit in
        CompareCommitRow(commit: commit)
          .onTapGesture(count: 2) { open(commit.hash) }
          .contextMenu {
            Button("Show in Graph") { open(commit.hash) }
            Button("Copy Hash") { repo.copy(commit.hash) }
          }
      }
      if total > list.count {
        Text("\(total - list.count) more not listed").font(Theme.small).foregroundStyle(Theme.muted).padding(.horizontal, 14).padding(.vertical, 6)
      }
    } header: { header(title, detail: Format.commits(total)) }
  }

  @ViewBuilder
  private var files: some View {
    if data.files.isEmpty {
      Text("No files differ.").font(Theme.small).foregroundStyle(Theme.muted).padding(.horizontal, 14).padding(.vertical, 8)
    } else {
      VStack(spacing: 0) {
        FileTreeList(files: ordered, scope: "compare", inset: 14, onOpen: openDiff) { file, depth in
          InspectorFileRow(file: file, depth: depth, open: openDiff, isOpen: isOpen(file))
            .overlay(alignment: .trailing) {
              if conflicts.contains(file.path) { Text("conflict").font(Theme.small).foregroundStyle(Theme.running).padding(.trailing, 60) }
            }
            .padding(.horizontal, 14)
        }
      }
      .padding(.bottom, 12)
    }
  }

  // Files that would conflict come first, as in the extension.
  private var ordered: [FileChange] {
    data.files.filter { conflicts.contains($0.path) } + data.files.filter { !conflicts.contains($0.path) }
  }

  private func isOpen(_ file: FileChange) -> Bool {
    if case .compare(_, _, _, let open) = repo.diffTarget { return open.path == file.path }
    return false
  }

  private func openDiff(_ file: FileChange) {
    Task { await repo.showDiff(.compare(base: data.base, target: data.target, mode: data.mode, file: file)) }
  }

  private func open(_ hash: String) {
    app.section = .graph
    Task { await repo.reveal(hash) }
  }

  private func header(_ title: String, detail: String) -> some View {
    HStack {
      Text(title).font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase).foregroundStyle(Theme.muted).lineLimit(1)
      Spacer()
      Text(detail).font(Theme.small).foregroundStyle(Theme.muted)
    }
    .padding(.horizontal, 14).padding(.vertical, 6)
    .frame(maxWidth: .infinity)
    .background(Theme.bar)
  }
}

private struct CompareCommitRow: View {
  let commit: CommitRecord

  var body: some View {
    HStack(spacing: 10) {
      CommitAvatar(name: commit.authorName, key: avatarKey(commit.authorEmail), size: 18)
      Text(commit.subject).font(Theme.base).lineLimit(1)
      Spacer(minLength: 8)
      Text(commit.authorName).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1)
      Text(shortHash(commit.hash)).font(Theme.mono).foregroundStyle(Theme.muted)
      Text(Format.age(commit.authorTime)).font(Theme.small).foregroundStyle(Theme.muted).frame(width: 78, alignment: .trailing)
    }
    .padding(.horizontal, 14).padding(.vertical, 4)
    .contentShape(Rectangle())
    .accessibilityElement(children: .combine)
  }
}
