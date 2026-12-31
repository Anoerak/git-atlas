import GitAtlasKit
import SwiftUI

private struct Flag { let label: String; let tint: Color; let tip: (HealthBranch, String) -> String }

private let flags: [(test: (HealthBranch) -> Bool, flag: Flag)] = [
  ({ $0.merged }, Flag(label: String(localized: "Merged"), tint: Theme.merged) { _, base in String(localized: "Every commit is already in \(base)") }),
  ({ $0.gone }, Flag(label: String(localized: "Gone"), tint: Theme.running) { _, _ in String(localized: "The remote branch it tracked was deleted, usually after a pull request was merged") }),
  ({ $0.stale }, Flag(label: String(localized: "Stale"), tint: Theme.muted) { branch, _ in String(localized: "No commit since \(Format.absolute(branch.time))") }),
  ({ $0.localOnly }, Flag(label: String(localized: "Local only"), tint: Theme.failing) { _, _ in String(localized: "Has commits that exist on no remote and in no other branch") }),
]

struct HealthRow: View {
  let branch: HealthBranch
  let base: String
  let ticked: Bool
  let tick: (Bool) -> Void

  var body: some View {
    HStack(spacing: 10) {
      Toggle("Select \(branch.name)", isOn: Binding(get: { ticked }, set: tick)).toggleStyle(.checkbox).labelsHidden().disabled(!branch.isDeletable)
      Image(systemName: branch.kind == .remote ? "cloud" : "arrow.triangle.branch").foregroundStyle(Theme.secondary).frame(width: 16)
      Text(branch.name).font(Theme.base).lineLimit(1).truncationMode(.middle).help(branch.name)
      if let reason = branch.protectedReason {
        Label(reason, systemImage: "lock.fill").font(Theme.small).foregroundStyle(Theme.muted)
      } else {
        ForEach(flags.indices, id: \.self) { index in
          if flags[index].test(branch) { chip(flags[index].flag) }
        }
      }
      Spacer(minLength: 8)
      if let ahead = branch.ahead, let behind = branch.behind {
        Text("↑\(ahead) ↓\(behind)").font(Theme.mono).foregroundStyle(Theme.secondary)
          .help("Commits that \(base) does not have: \(ahead). Commits it has and this branch does not: \(behind).")
      }
      Text(Format.age(branch.time)).font(Theme.small).foregroundStyle(Theme.muted).frame(width: 78, alignment: .trailing).help(Format.absolute(branch.time))
      Text(branch.author).font(Theme.small).foregroundStyle(Theme.secondary).lineLimit(1).frame(width: 110, alignment: .leading)
    }
    .padding(.horizontal, 20).padding(.vertical, 6)
    .background(ticked ? Theme.rowSelected.opacity(0.5) : .clear)
    .opacity(branch.isDeletable ? 1 : 0.7)
    .contentShape(Rectangle())
    .accessibilityElement(children: .contain)
  }

  private func chip(_ flag: Flag) -> some View {
    Text(flag.label).font(.system(size: 10.5, weight: .semibold)).foregroundStyle(flag.tint)
      .padding(.horizontal, 6).padding(.vertical, 1).background(flag.tint.opacity(0.14), in: Capsule()).help(flag.tip(branch, base))
  }
}
