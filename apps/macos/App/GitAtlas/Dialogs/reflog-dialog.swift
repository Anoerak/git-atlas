import GitAtlasKit
import SwiftUI

// Where HEAD has been, newest first: put the branch back to an entry, keep one as a new branch, or undo the last move.
struct ReflogDialogView: View {
  let repo: RepoModel

  private var data: ReflogData? { repo.reflogDialog?.data }

  var body: some View {
    DialogFrame(title: String(localized: "Undo and reflog"), subtitle: subtitle, note: String(localized: "Git trims the reflog after 90 days, and after 30 for commits no branch reaches.")) {
      list
    } buttons: {
      Button("Close") { repo.reflogDialog = nil }.keyboardShortcut(.cancelAction)
      Button { Task { await repo.undoFromDialog() } } label: { Label(data?.undo?.title ?? String(localized: "Undo"), systemImage: "arrow.uturn.backward") }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
        .disabled(data?.undo == nil).help(data?.undo?.detail ?? data?.undoReason ?? "")
    }
    .frame(width: 660, height: 520)
  }

  private var subtitle: String {
    guard let data else { return "" }
    let base = String(localized: "Where HEAD has been, newest first.")
    guard let branch = data.branch else { return String(localized: "\(base) HEAD is detached, so an entry can become a branch but the branch cannot be restored.") }
    return String(localized: "\(base) Restore puts \(branch) back to an entry, and Branch keeps one as a new branch.")
  }

  @ViewBuilder
  private var list: some View {
    if let data {
      if data.entries.isEmpty {
        Text("There is no history yet.").foregroundStyle(Theme.muted).frame(maxWidth: .infinity, maxHeight: .infinity)
      } else {
        ScrollView {
          LazyVStack(spacing: 0) {
            ForEach(Array(data.entries.enumerated()), id: \.offset) { index, entry in
              ReflogRow(repo: repo, entry: entry, current: index == 0)
              Divider().padding(.leading, 20)
            }
          }
        }
      }
    } else {
      ProgressView().controlSize(.small).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
  }
}

private struct ReflogRow: View {
  let repo: RepoModel
  let entry: ReflogEntry
  // The newest entry is where HEAD is now, so there is nothing to go back to.
  let current: Bool

  var body: some View {
    HStack(spacing: 10) {
      Text(entry.kind.label).font(Theme.small.weight(.medium)).foregroundStyle(Theme.secondary)
        .frame(width: 76, alignment: .leading)
      Text(entry.text.isEmpty ? String(localized: "No description") : entry.text).font(Theme.base).lineLimit(1).help(entry.subject)
      Spacer(minLength: 8)
      if current {
        Text("now").font(Theme.small).foregroundStyle(Theme.accent).padding(.horizontal, 7).padding(.vertical, 1).background(Theme.accent.opacity(0.14), in: Capsule())
      } else {
        if entry.restorable { Button("Restore") { Task { await repo.restoreFromDialog(entry.hash) } }.help("Put the branch back to this entry") }
        Button("Branch") { Task { await repo.branchFromDialog(entry.hash) } }.help("Keep this entry as a new branch")
      }
      Text(shortHash(entry.hash)).font(Theme.mono).foregroundStyle(Theme.muted)
      Text(Format.age(entry.time)).font(Theme.small).foregroundStyle(Theme.muted).frame(width: 78, alignment: .trailing).help(Format.absolute(entry.time))
    }
    .controlSize(.small)
    .padding(.horizontal, 20).padding(.vertical, 6)
    .accessibilityElement(children: .contain)
  }
}
