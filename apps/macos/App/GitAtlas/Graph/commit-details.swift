import GitAtlasKit
import SwiftUI

// The inspector right of the graph: the selected commit's message, parents and files.
struct CommitDetails: View {
  let view: CommitView?
  var open: ((FileChange) -> Void)? = nil
  // The path whose diff is open for this commit.
  var openPath: String?

  var body: some View {
    ScrollView {
      if let view {
        let detail = view.detail
        VStack(alignment: .leading, spacing: 10) {
          Text(detail.subject).font(.system(size: 14, weight: .semibold)).foregroundStyle(Theme.strong).lineSpacing(2)
          HStack(spacing: 8) {
            CommitAvatar(name: detail.authorName, key: view.authorAvatar)
            Text(detail.authorName)
            Text(Format.absolute(detail.authorTime)).foregroundStyle(Theme.faint)
          }
          if !detail.body.isEmpty {
            Text(detail.body).font(.system(size: 12)).foregroundStyle(Theme.secondary).lineSpacing(3)
          }
          KeyValue(label: String(localized: "Commit"), value: shortHash(detail.hash))
          if !detail.parents.isEmpty { KeyValue(label: detail.parents.count > 1 ? String(localized: "Parents") : String(localized: "Parent"), value: detail.parents.map(shortHash).joined(separator: "  ")) }
          HStack {
            Text(String(localized: "\(view.files.count) files changed")).font(.system(size: 11, weight: .semibold)).tracking(0.55).textCase(.uppercase)
              .foregroundStyle(Theme.muted)
            Spacer()
            FileViewTools(lists: [ScopedFiles(scope: "commit", files: view.files)])
          }
          .padding(.top, 4)
          VStack(spacing: 0) {
            FileTreeList(files: view.files, scope: "commit", inset: 0, onOpen: open) { file, depth in InspectorFileRow(file: file, depth: depth, open: open, isOpen: openPath == file.path) }
          }
        }
        .padding(14)
        .frame(maxWidth: .infinity, alignment: .leading)
      } else {
        Text("Select a commit to see its message and files.").foregroundStyle(Theme.muted).padding(14)
      }
    }
  }
}

private struct KeyValue: View {
  let label: String
  let value: String

  var body: some View {
    HStack(spacing: 8) {
      Text(label).foregroundStyle(Theme.muted).frame(width: 76, alignment: .leading)
      Text(value).font(.system(size: 12, design: .monospaced))
    }
    .font(.system(size: 12))
  }
}

// One file of a commit or of the working tree: a status letter, the name, its folder dimmed, and the lines changed.
struct FileLine: View {
  let file: FileChange
  var height: CGFloat = 24
  // The flat list shows each file's folder after its name; the tree shows it as the row's parent.
  var showFolder = true

  private var name: String { file.path.split(separator: "/").last.map(String.init) ?? file.path }
  private var folder: String { file.path.contains("/") ? String(file.path.dropLast(name.count)) : "" }

  var body: some View {
    HStack(spacing: 8) {
      StatusChip(status: file.status)
      HStack(spacing: 4) {
        Text(name).lineLimit(1).layoutPriority(1)
        if showFolder { Text(folder).foregroundStyle(Theme.faint).lineLimit(1).truncationMode(.head) }
      }
      Spacer(minLength: 4)
      LineStats(file: file)
    }
    .frame(height: height)
  }
}

struct StatusChip: View {
  let status: ChangeStatus

  var body: some View {
    Text(status.rawValue)
      .font(.system(size: 9.5, weight: .bold)).foregroundStyle(status.tint)
      .frame(width: 15, height: 15)
      .background(status.tint.opacity(0.2), in: RoundedRectangle(cornerRadius: 4))
  }
}

struct LineStats: View {
  let additions: Int?
  let deletions: Int?

  init(file: FileChange) { self.init(additions: file.additions, deletions: file.deletions) }
  init(additions: Int?, deletions: Int?) {
    self.additions = additions
    self.deletions = deletions
  }

  var body: some View {
    HStack(spacing: 6) {
      if let additions, additions > 0 { Text("+\(additions)").foregroundStyle(Theme.added) }
      if let deletions, deletions > 0 { Text("−\(deletions)").foregroundStyle(Theme.removed) }
    }
    .font(.system(size: 11, design: .monospaced))
  }
}
