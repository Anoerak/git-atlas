import GitAtlasKit
import SwiftUI

// The story of one commit: who has it, how it reached the main branch and the others, and the first release that carries it.
struct WhereDialogView: View {
  let repo: RepoModel

  private var dialog: WhereDialog? { repo.whereDialog }

  private var subtitle: String {
    if let error = dialog?.error { return error }
    guard let data = dialog?.data else { return String(localized: "Looking through your local history…") }
    return "\(data.subject) · \(shortName(of: data.author)) · \(Format.ago(data.time))"
  }

  var body: some View {
    DialogFrame(title: String(localized: "Where did \(shortHash(dialog?.hash ?? "")) go?"), subtitle: subtitle, note: String(localized: "Read only, worked out from your local history."), noteIsError: false) {
      if let data = dialog?.data {
        ScrollView {
          VStack(alignment: .leading, spacing: 16) {
            stats(data)
            VStack(alignment: .leading, spacing: 0) {
              ForEach(Array(data.steps.enumerated()), id: \.offset) { index, step in WhereStepRow(step: step, last: index == data.steps.count - 1) }
            }
            names(String(localized: "Branches that have it"), data.have, off: false)
            names(String(localized: "Branches that do not"), data.missing, off: true)
          }
          .padding(.horizontal, 20).padding(.bottom, 12).frame(maxWidth: .infinity, alignment: .leading)
        }
      }
    } buttons: {
      Menu("Cherry-pick onto a branch…") {
        ForEach(repo.localBranchNames, id: \.self) { branch in Button(branch) { pick(onto: branch) } }
      }.disabled(repo.localBranchNames.isEmpty).fixedSize()
      Button { repo.copyWhere() } label: { Label("Copy as text", systemImage: "doc.on.doc") }.disabled(dialog?.data == nil)
      Button("Close") { repo.closeWhere() }.keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
    }
    .frame(width: 560, height: 560)
  }

  private func pick(onto branch: String) {
    guard let hash = dialog?.hash else { return }
    repo.closeWhere()
    Task { await repo.openPick(hash: hash, target: branch) }
  }

  private func stats(_ data: WhereData) -> some View {
    HStack(spacing: 10) {
      stat("\(data.stats.branches)", String(localized: "branches contain it"))
      stat("\(data.stats.tags)", String(localized: "tags contain it"))
      if let number = data.stats.pullRequest { stat("#\(number)", String(localized: "pull request that merged it")) }
    }
  }

  private func stat(_ value: String, _ label: String) -> some View {
    VStack(alignment: .leading, spacing: 1) {
      Text(value).font(.system(size: 18, weight: .semibold))
      Text(label).font(Theme.small).foregroundStyle(Theme.secondary)
    }
    .padding(.horizontal, 12).padding(.vertical, 8).background(Theme.field, in: RoundedRectangle(cornerRadius: 8))
  }

  @ViewBuilder
  private func names(_ title: String, _ list: [String], off: Bool) -> some View {
    VStack(alignment: .leading, spacing: 6) {
      Text(title).font(.system(size: 11, weight: .semibold)).textCase(.uppercase).foregroundStyle(Theme.muted)
      if list.isEmpty { Text("None").font(Theme.small).foregroundStyle(Theme.muted) }
      else { FlowLayout(spacing: 4) { ForEach(list, id: \.self) { WhereChip(name: $0, off: off) } } }
    }
  }
}

struct WhereChip: View {
  let name: String
  var off = false

  var body: some View {
    Label(name, systemImage: "arrow.triangle.branch").font(.system(size: 11)).lineLimit(1)
      .padding(.horizontal, 7).padding(.vertical, 2).background(Theme.ink(off ? 0.04 : 0.1), in: Capsule())
      .foregroundStyle(off ? Theme.muted : Theme.text)
  }
}

private struct WhereStepRow: View {
  let step: WhereStep
  let last: Bool

  var body: some View {
    HStack(alignment: .top, spacing: 12) {
      VStack(spacing: 0) {
        marker.padding(.top, 4)
        if !last { Rectangle().fill(Theme.ink(0.15)).frame(width: 1).frame(maxHeight: .infinity) }
      }
      .frame(width: 12)
      VStack(alignment: .leading, spacing: 3) {
        HStack(spacing: 6) {
          (Text(step.strong).fontWeight(.semibold) + Text(step.rest)).foregroundStyle(step.pending ? Theme.secondary : Theme.text)
          if let chip = step.chip { WhereChip(name: chip) }
        }
        Text(step.detail).font(Theme.small).foregroundStyle(Theme.secondary).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
      }
      .padding(.bottom, last ? 0 : 14)
    }
  }

  @ViewBuilder private var marker: some View {
    if step.pending { Circle().strokeBorder(Theme.muted, style: StrokeStyle(lineWidth: 1.5, dash: [2, 2])).frame(width: 10, height: 10) }
    else { Circle().fill(Theme.accent).frame(width: 10, height: 10) }
  }
}
