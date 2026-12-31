import GitAtlasKit
import SwiftUI

// Takes files out of every commit of every branch and tag: choose, look at what would change, then do it.
struct RemovalDialogView: View {
  let repo: RepoModel

  private var dialog: RemovalDialog { repo.removalDialog ?? RemovalDialog() }

  var body: some View {
    DialogFrame(title: String(localized: "Remove a File from History"),
                subtitle: String(localized: "Revoke or change a leaked secret first: removing it does not make it safe again."),
                note: dialog.failure ?? "", noteIsError: true) {
      content
    } buttons: {
      buttons
    }
    .frame(width: 660, height: 560)
    .interactiveDismissDisabled(dialog.rewriting)
  }

  @ViewBuilder
  private var content: some View {
    if let working = dialog.working {
      busy(working)
    } else if dialog.removed {
      outcome
    } else if let blocker = dialog.blocker {
      Text(blocker).font(Theme.base).foregroundStyle(Theme.muted).multilineTextAlignment(.center)
        .padding(.horizontal, 40).frame(maxWidth: .infinity, maxHeight: .infinity)
    } else if let plan = dialog.plan {
      preview(plan)
    } else if dialog.paths == nil {
      busy(String(localized: "Reading the history"))
    } else {
      chooser
    }
  }

  private func busy(_ label: String) -> some View {
    VStack(spacing: 8) {
      ProgressView().controlSize(.small)
      Text(label).font(Theme.small).foregroundStyle(Theme.muted)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }

  private var chooser: some View {
    VStack(spacing: 0) {
      TextField("Search for a file", text: Binding(get: { dialog.query }, set: { repo.removalDialog?.query = $0 }))
        .textFieldStyle(.roundedBorder)
        .padding(.horizontal, 20).padding(.bottom, 8)
      Divider()
      ScrollView {
        LazyVStack(spacing: 0) {
          ForEach(dialog.matches, id: \.self) { path in
            Button {
              repo.toggleRemovalPath(path)
            } label: {
              HStack(spacing: 8) {
                Image(systemName: dialog.chosen.contains(path) ? "checkmark.circle.fill" : "circle")
                  .foregroundStyle(dialog.chosen.contains(path) ? Color.accentColor : Theme.muted)
                Text(path).font(Theme.base).lineLimit(1).truncationMode(.middle)
                Spacer(minLength: 0)
              }
              .padding(.horizontal, 20).padding(.vertical, 5)
              .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
          }
        }
      }
    }
  }

  private func preview(_ plan: RemovalPlan) -> some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 12) {
        files(plan.paths)
        Grid(alignment: .leadingFirstTextBaseline, horizontalSpacing: 14, verticalSpacing: 5) {
          fact("Commits that have it", "\(plan.holding)")
          fact("Commits that get a new id", "\(plan.rewritten)")
          if !plan.branches.isEmpty { fact("Branches that change", plan.branches.joined(separator: ", ")) }
          if !plan.tags.isEmpty { fact("Tags that change", plan.tags.joined(separator: ", ")) }
          if !plan.remoteBranches.isEmpty { fact("Need a force push", plan.remoteBranches.joined(separator: ", ")) }
          if plan.unsigned > 0 { fact("Commits that lose their signature", "\(plan.unsigned)") }
        }
        if !plan.twins.isEmpty {
          VStack(alignment: .leading, spacing: 4) {
            warning("The same content is also at these paths, and stays there unless you add them:")
            ForEach(plan.twins.prefix(10), id: \.self) { path in
              HStack {
                Text(path).font(Theme.base).lineLimit(1).truncationMode(.middle)
                Spacer(minLength: 8)
                Button("Add") {
                  repo.toggleRemovalPath(path)
                  repo.previewRemoval()
                }
                .controlSize(.small)
              }
            }
          }
        }
        if !plan.others.isEmpty { warning("These would still hold the old commits: \(plan.others.prefix(5).joined(separator: ", "))") }
        remoteNote
        Toggle("Save a backup first. It still holds the file.", isOn: Binding(get: { dialog.backup }, set: { repo.removalDialog?.backup = $0 }))
        Toggle("Add the file to .gitignore if it is still in the folder", isOn: Binding(get: { dialog.ignore }, set: { repo.removalDialog?.ignore = $0 }))
      }
      .font(Theme.base)
      .padding(.horizontal, 20).padding(.bottom, 14)
      .frame(maxWidth: .infinity, alignment: .leading)
    }
  }

  private var outcome: some View {
    ScrollView {
      VStack(alignment: .leading, spacing: 12) {
        if let plan = dialog.applied {
          files(plan.paths)
          Label("Removed here. Branches and tags changed: \(plan.branches.count + plan.tags.count)", systemImage: "checkmark.circle")
        }
        if let file = dialog.backupFile { Text("Backup, with the file in it: \(file)").foregroundStyle(Theme.muted).textSelection(.enabled) }
        if let pending = dialog.pending, !pending.isEmpty {
          warning("The remote still has it. Until you force push, do not pull: that brings the old commits back.")
          Text((pending.remoteBranches + pending.tags).joined(separator: ", ")).foregroundStyle(Theme.muted)
        } else if dialog.pushed {
          Label("The remote has the new history.", systemImage: "checkmark.circle")
        }
        if !dialog.keptTags.isEmpty { warning("Left as they are, because they differ on the remote: \(dialog.keptTags.joined(separator: ", "))") }
        if let leftover = dialog.leftover {
          if leftover.isEmpty {
            Label("The removed content is gone from this repository.", systemImage: "checkmark.circle")
          } else {
            warning("The content is still here, at: \(leftover.prefix(5).joined(separator: ", "))")
          }
        }
        remoteNote
      }
      .font(Theme.base)
      .padding(.horizontal, 20).padding(.bottom, 14)
      .frame(maxWidth: .infinity, alignment: .leading)
    }
  }

  private var remoteNote: some View {
    Text("Other clones and forks keep what they have, and GitHub can still show old commits through pull requests and its caches. GitHub Support can purge those.")
      .font(Theme.small).foregroundStyle(Theme.muted).fixedSize(horizontal: false, vertical: true)
  }

  private func files(_ paths: [String]) -> some View {
    VStack(alignment: .leading, spacing: 2) {
      ForEach(paths, id: \.self) { Text($0).font(Theme.base.weight(.medium)).textSelection(.enabled) }
    }
  }

  private func fact(_ label: LocalizedStringKey, _ value: String) -> some View {
    GridRow {
      Text(label).foregroundStyle(Theme.muted)
      Text(value).textSelection(.enabled).fixedSize(horizontal: false, vertical: true)
    }
  }

  private func warning(_ text: LocalizedStringKey) -> some View {
    Label { Text(text).fixedSize(horizontal: false, vertical: true) } icon: { Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.orange) }
  }

  @ViewBuilder
  private var buttons: some View {
    if dialog.rewriting {
      EmptyView()
    } else if dialog.removed {
      if dialog.waiting {
        Button("Give Up the Push") { Task { await repo.giveUpRemovalHistoryPush() } }
        Button("Force Push…") { Task { await repo.pushRemovalHistory() } }
      } else if dialog.leftover?.isEmpty != true {
        Button("Delete Old Commits…") { Task { await repo.purgeRemovedCommits() } }
      }
      Button("Close") { repo.closeRemoval() }.keyboardShortcut(.cancelAction)
    } else {
      if dialog.plan != nil { Button("Back") { repo.leaveRemovalPreview() } }
      Button("Cancel") { repo.closeRemoval() }.keyboardShortcut(.cancelAction)
      if dialog.plan != nil {
        Button("Remove…", role: .destructive) { Task { await repo.applyRemovalPlan() } }.disabled(dialog.working != nil)
      } else {
        Button("Preview") { repo.previewRemoval() }
          .keyboardShortcut(.defaultAction)
          .disabled(dialog.chosen.isEmpty || dialog.blocker != nil || dialog.paths == nil || dialog.working != nil)
      }
    }
  }
}
