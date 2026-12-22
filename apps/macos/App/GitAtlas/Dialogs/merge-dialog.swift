import GitAtlasKit
import SwiftUI

// Merging a branch or commit into the checked-out branch: the trial merge says first whether it would conflict and what it would bring.
struct MergeDialogView: View {
  let repo: RepoModel

  private var dialog: MergeDialog? { repo.mergeDialog }
  private var preview: MergePreview? { dialog?.preview }
  private var block: String? { preview.flatMap { stagedBlock($0, mode: dialog?.mode ?? .fastForward) } }
  private var shown: String { dialog.map { isFullHash($0.target) ? shortHash($0.target) : $0.target } ?? "" }

  var body: some View {
    DialogFrame(title: "Merge \(shown) into \(dialog?.into ?? "")", subtitle: subtitle, note: "Nothing in your repository changes until you press Merge.") {
      ScrollView {
        VStack(alignment: .leading, spacing: 14) {
          PreviewList { rows }
          VStack(alignment: .leading, spacing: 10) {
            RadioRow(title: "Fast-forward when possible", hint: fastForwardHint(preview), selected: dialog?.mode == .fastForward) { repo.mergeDialog?.mode = .fastForward }
            RadioRow(title: "Always create a merge commit", hint: "git merge --no-ff", selected: dialog?.mode == .noFastForward) { repo.mergeDialog?.mode = .noFastForward }
          }
        }
        .padding(.horizontal, 20).padding(.bottom, 12).frame(maxWidth: .infinity, alignment: .leading)
      }
    } buttons: {
      Button("Cancel") { repo.closeMerge() }.keyboardShortcut(.cancelAction)
      Button(mergeConfirmLabel(preview)) { Task { await repo.confirmMerge() } }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent).disabled(disabled).help(block ?? "")
    }
    .frame(width: 520, height: 440)
  }

  private var disabled: Bool { (preview == nil && dialog?.error == nil) || preview?.incomingCount == 0 || block != nil }

  private var subtitle: String {
    guard let preview else { return dialog?.error == nil ? "Checking what the merge would do…" : "" }
    if !preview.supported || preview.error != nil || preview.incomingCount == 0 { return preview.error == nil ? incomingSummary(preview) : "" }
    return "\(incomingSummary(preview)) · +\(preview.additions) −\(preview.deletions)"
  }

  @ViewBuilder private var rows: some View {
    if let error = dialog?.error {
      PreviewRow(tone: .warn, title: error)
    } else if let preview {
      previewRows(preview)
    } else {
      PreviewRow(tone: .busy, title: "Checking what the merge would do…")
    }
  }

  @ViewBuilder private func previewRows(_ preview: MergePreview) -> some View {
    if !preview.supported {
      PreviewRow(tone: .warn, title: "This version of git cannot preview a merge. You can still merge.")
    } else if let error = preview.error {
      PreviewRow(tone: .warn, title: error)
    } else {
      if !preview.conflicts.isEmpty {
        PreviewRow(tone: .warn, title: mergeConflictTitle(preview.conflicts.count), note: "checked just now")
        ForEach(preview.conflicts.prefix(8), id: \.self) { PreviewRow(tone: .plain, symbol: "doc", title: $0, mono: true) }
        if preview.conflicts.count > 8 { PreviewRow(tone: .plain, symbol: "ellipsis", title: "and \(preview.conflicts.count - 8) more") }
      } else if preview.incomingCount > 0 {
        PreviewRow(tone: .ok, title: preview.fastForward ? "Can be fast-forwarded, nothing to resolve" : "No conflicts", note: "checked just now")
      }
      if let block { PreviewRow(tone: .warn, title: block, note: preview.staged.prefix(2).joined(separator: " ")) }
      let overlapping = !preview.overlap.isEmpty
      if preview.incomingCount > 0, preview.uncommitted > 0, block == nil || overlapping {
        PreviewRow(tone: overlapping ? .warn : .ok, title: overlapText(preview), note: preview.overlap.prefix(3).joined(separator: " "))
      }
      if preview.incomingCount > 0 {
        PreviewRow(tone: .plain, symbol: "circle.fill", title: "\(preview.incomingCount) \(preview.incomingCount == 1 ? "commit comes" : "commits come") in", note: preview.incoming.map(shortHash).joined(separator: " "))
      }
    }
  }
}
