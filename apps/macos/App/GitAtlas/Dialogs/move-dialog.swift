import GitAtlasKit
import SwiftUI

// Moving a local branch to a commit: what changes, whether it is a fast-forward, and what happens to the checked-out files.
struct MoveDialogView: View {
  let repo: RepoModel

  private var dialog: MoveDialog? { repo.moveDialog }
  private var plan: MovePlan? { dialog?.plan }
  private var blocked: Bool { plan.map(isBlocked) ?? true }

  var body: some View {
    DialogFrame(
      title: plan.map(moveTitle) ?? String(localized: "Move \(dialog?.branch ?? "") to \(shortHash(dialog?.hash ?? ""))"),
      subtitle: dialog?.error ?? plan?.subject ?? "", note: plan.map(moveOldPositionNote) ?? ""
    ) {
      ScrollView {
        VStack(alignment: .leading, spacing: 14) {
          if let plan { header(plan) }
          PreviewList { rows }
          if let plan, !(isForward(plan) ? plan.adds : plan.leaves).isEmpty { commits(plan) }
        }
        .padding(.horizontal, 20).padding(.bottom, 12).frame(maxWidth: .infinity, alignment: .leading)
      }
    } buttons: {
      Button("Cancel") { repo.closeMove() }.keyboardShortcut(.cancelAction)
      Button(plan.map(moveConfirmLabel) ?? String(localized: "Move branch")) { Task { await repo.confirmMove() } }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent).tint(plan.map(isForward) == false ? Theme.failing : Theme.accent).disabled(blocked)
    }
    .frame(width: 520, height: 440)
  }

  private func header(_ plan: MovePlan) -> some View {
    HStack(spacing: 8) {
      Label(plan.branch, systemImage: "arrow.triangle.branch").font(.system(size: 12.5, weight: .semibold))
      Text("\(shortHash(plan.from)) → \(shortHash(plan.to))").font(Theme.mono).foregroundStyle(Theme.secondary)
    }
  }

  @ViewBuilder private var rows: some View {
    if let error = dialog?.error {
      PreviewRow(tone: .warn, title: error)
    } else if let plan {
      let head = moveHeadline(plan)
      PreviewRow(tone: head.ok ? .ok : .warn, title: head.text, note: head.note)
      PreviewRow(tone: blocked ? .warn : .ok, title: moveCheckoutRow(plan))
      if let upstream = moveUpstreamRow(plan) { PreviewRow(tone: .plain, symbol: "cloud", title: upstream) }
    } else {
      PreviewRow(tone: .busy, title: String(localized: "Checking what the move would do…"))
    }
  }

  private func commits(_ plan: MovePlan) -> some View {
    let shown = isForward(plan) ? plan.adds : plan.leaves
    let total = isForward(plan) ? plan.addCount : plan.leaveCount
    return VStack(alignment: .leading, spacing: 6) {
      Text(moveListHeading(plan)).font(.system(size: 11, weight: .semibold)).foregroundStyle(Theme.muted)
      PreviewList {
        ForEach(shown, id: \.hash) { commit in PreviewRow(tone: .plain, symbol: "circle.fill", title: commit.subject, note: shortHash(commit.hash)) }
        if total > planListLength { PreviewRow(tone: .plain, symbol: "ellipsis", title: String(localized: "and \(total - planListLength) more")) }
      }
    }
  }
}
