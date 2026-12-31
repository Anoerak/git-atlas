import GitAtlasKit
import SwiftUI

// Cherry-picking a commit onto another local branch: the result is built on a copy first, so the dialog can say whether it applies cleanly.
struct PickDialogView: View {
  let repo: RepoModel

  private var dialog: PickDialog? { repo.pickDialog }
  private var plan: PickPlan? { dialog?.plan }
  private var usable: Bool { plan?.usable ?? false }
  private var conflicted: Bool { !(plan?.conflicts.isEmpty ?? true) && plan?.current == false }

  var body: some View {
    DialogFrame(title: plan.map(pickTitle) ?? String(localized: "Cherry-pick \(shortHash(dialog?.hash ?? "")) onto \(dialog?.target ?? "")"), subtitle: subtitle,
                note: plan?.current == true ? pickCurrentNote : pickSafeNote) {
      ScrollView {
        VStack(alignment: .leading, spacing: 14) {
          if let plan { Text("\(shortHash(plan.hash)) \(plan.subject)").font(Theme.mono).foregroundStyle(Theme.secondary).lineLimit(2) }
          PreviewList { rows }
          if conflicted, let target = dialog?.target { Text(conflictExplain(target)).font(Theme.small).foregroundStyle(Theme.secondary).fixedSize(horizontal: false, vertical: true) }
          if let plan, usable { options(plan) }
        }
        .padding(.horizontal, 20).padding(.bottom, 12).frame(maxWidth: .infinity, alignment: .leading)
      }
    } buttons: {
      Button("Cancel") { repo.closePick() }.keyboardShortcut(.cancelAction)
      if conflicted, let target = dialog?.target { Button("Check out \(target)…") { Task { await repo.checkoutPickTarget() } } }
      Button(plan.map(pickConfirmLabel) ?? String(localized: "Cherry-pick")) { Task { await repo.confirmPick() } }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent).disabled(!usable)
    }
    .frame(width: 620, height: 540)
  }

  private func counts(_ additions: Int?, _ deletions: Int?) -> String { "+\(additions ?? 0) −\(deletions ?? 0)" }

  private var subtitle: String {
    if let error = dialog?.error { return error }
    guard let plan else { return "" }
    let additions = plan.files.reduce(0) { $0 + ($1.additions ?? 0) }
    let deletions = plan.files.reduce(0) { $0 + ($1.deletions ?? 0) }
    return "\(String(localized: "\(plan.files.count) files change")) · \(counts(additions, deletions))"
  }

  @ViewBuilder private var rows: some View {
    if let error = dialog?.error {
      PreviewRow(tone: .warn, title: error)
    } else if let plan {
      planRows(plan)
    } else {
      PreviewRow(tone: .busy, title: String(localized: "Checking what the cherry-pick would do…"))
    }
  }

  @ViewBuilder private func planRows(_ plan: PickPlan) -> some View {
    if plan.alreadyHas {
      PreviewRow(tone: .warn, title: String(localized: "\(plan.target) already has this commit."))
    } else if plan.empty && !plan.current {
      PreviewRow(tone: .warn, title: String(localized: "\(plan.target) already has this change, so there is nothing to add."))
    } else if plan.current {
      PreviewRow(tone: .plain, symbol: "circle.fill", title: pickCurrentNote)
    } else if !plan.supported {
      PreviewRow(tone: .warn, title: noMergeTreeNote)
    } else if let error = plan.error {
      PreviewRow(tone: .warn, title: error)
    } else {
      let bad = plan.files.filter { $0.conflict != nil }
      if bad.isEmpty { PreviewRow(tone: .ok, title: String(localized: "Applies cleanly"), note: String(localized: "checked just now")) } else { PreviewRow(tone: .warn, title: conflictHeading(bad.count), note: String(localized: "checked just now")) }
      ForEach(plan.files.prefix(8), id: \.path) { file in
        if let conflict = file.conflict { PreviewRow(tone: .warn, symbol: "doc", title: file.path, note: conflict, mono: true) }
        else { PreviewRow(tone: bad.isEmpty ? .plain : .ok, symbol: bad.isEmpty ? "doc" : nil, title: file.path, note: counts(file.additions, file.deletions), mono: true) }
      }
      if plan.files.count > 8 { PreviewRow(tone: .plain, symbol: "ellipsis", title: String(localized: "and \(plan.files.count - 8) more")) }
      if let note = plan.note { PreviewRow(tone: .plain, symbol: "circle.fill", title: note) }
      if bad.isEmpty {
        let remote = repo.refs?.branches.first { $0.name == plan.target }?.upstream
        PreviewRow(tone: .plain, symbol: "circle.fill", title: advanceText(plan, remote: remote))
      }
    }
  }

  @ViewBuilder private func options(_ plan: PickPlan) -> some View {
    let head = repo.headName ?? String(localized: "the current branch")
    if !plan.current {
      VStack(alignment: .leading, spacing: 10) {
        RadioRow(title: String(localized: "Add it to \(plan.target) and stay on \(head)"), hint: stayHint(plan.uncommitted), selected: dialog?.checkout == false) { repo.pickDialog?.checkout = false }
        RadioRow(title: String(localized: "Check out \(plan.target) afterwards"), hint: checkoutHint(plan.uncommitted), selected: dialog?.checkout == true) { repo.pickDialog?.checkout = true }
      }
    }
    Toggle("Add the “(cherry picked from commit …)” line", isOn: Binding(get: { dialog?.record ?? true }, set: { repo.pickDialog?.record = $0 })).font(Theme.base)
    VStack(alignment: .leading, spacing: 2) {
      let lines = pickMessage(plan.message, hash: plan.hash, record: dialog?.record ?? true).components(separatedBy: "\n")
      Text(lines.first ?? "").font(.system(size: 12.5, weight: .semibold))
      Text(lines.dropFirst().joined(separator: "\n")).font(Theme.small).foregroundStyle(Theme.secondary)
    }
    .padding(10).frame(maxWidth: .infinity, alignment: .leading).background(Theme.field, in: RoundedRectangle(cornerRadius: 8))
  }
}
