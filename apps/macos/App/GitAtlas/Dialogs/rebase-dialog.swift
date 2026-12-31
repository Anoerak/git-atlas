import GitAtlasKit
import SwiftUI

// Choose what happens to each commit of the branch, drag to reorder, and see where git would stop before it starts.
struct RebaseDialogView: View {
  let repo: RepoModel
  @State private var selection: String?

  private var dialog: RebaseDialog? { repo.rebaseDialog }

  var body: some View {
    DialogFrame(title: String(localized: "Interactive rebase"), subtitle: subtitle, note: dialog?.failure ?? headline, noteIsError: dialog?.failure != nil) {
      if let dialog, let source = dialog.source, let plan = dialog.plan {
        VStack(spacing: 0) {
          RebaseTags(dialog: dialog, source: source, plan: plan)
          rows(dialog, source, plan)
          RebaseOptionsBar(repo: repo, source: source)
        }
      } else {
        ProgressView().controlSize(.small).frame(maxWidth: .infinity, maxHeight: .infinity)
      }
    } buttons: {
      Button("Cancel") { repo.closeRebase() }.keyboardShortcut(.cancelAction)
      Button("Start Rebase") { Task { await repo.startRebase() } }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
        .disabled(dialog?.plan == nil || dialog?.problem != nil)
        .help(dialog?.problem ?? String(localized: "Rewrite the branch with this plan"))
    }
    .frame(width: 780, height: 600)
  }

  private var subtitle: String {
    guard let source = dialog?.source else { return "" }
    return String(localized: "\(source.branch) onto \(source.label). Pick an action for each commit and drag a row to move it. The newest commit is on top.")
  }

  private var headline: String {
    guard let dialog, let plan = dialog.plan else { return "" }
    return GitAtlasKit.headline(plan.summary(dialog.index))
  }

  private func rows(_ dialog: RebaseDialog, _ source: RebaseSource, _ plan: RebasePlan) -> some View {
    let models = plan.rows(dialog.index, check: dialog.check, ontoLabel: source.label)
    return List(selection: $selection) {
      ForEach(models) { model in
        RebaseRowView(repo: repo, row: model, commit: dialog.index[model.hash]!, plan: plan)
          .tag(model.hash).moveDisabled(model.kind == .locked)
      }
      .onMove { from, to in
        guard let first = from.first, first < plan.order.count else { return }
        let before = to < plan.order.count ? plan.order[to] : nil
        repo.editRebase { $0.moving(plan.order[first], before: before) }
      }
    }
    .listStyle(.inset)
    .onKeyPress(characters: CharacterSet(charactersIn: "prsefdPRSEFD")) { press in
      guard let hash = selection, let action = actionForKey(press.characters) else { return .ignored }
      repo.editRebase { $0.setting(action, for: hash) }
      return .handled
    }
  }
}

private struct RebaseOptionsBar: View {
  let repo: RepoModel
  let source: RebaseSource

  var body: some View {
    HStack(spacing: 18) {
      Toggle(isOn: Binding(get: { repo.rebaseDialog?.options.autostash ?? true }, set: { repo.rebaseDialog?.options.autostash = $0 })) {
        Text(source.stashable == 0 ? String(localized: "Stash local changes if there are any") : String(localized: "Stash \(source.stashable) changed files and bring them back"))
      }
      Toggle(isOn: Binding(get: { repo.rebaseDialog?.options.backup ?? true }, set: { repo.rebaseDialog?.options.backup = $0 })) {
        Text("Keep the old branch as \(source.backupName)")
      }
      Spacer(minLength: 0)
    }
    .toggleStyle(.checkbox).font(Theme.small)
    .padding(.horizontal, 20).padding(.vertical, 10)
    .overlay(alignment: .top) { Divider() }
  }
}

private struct RebaseTags: View {
  let dialog: RebaseDialog
  let source: RebaseSource
  let plan: RebasePlan

  var body: some View {
    let steps = plan.steps(dialog.index)
    let tags = summaryTags(SummaryInput(
      summary: plan.summary(dialog.index), check: dialog.check, checking: dialog.checking, steps: steps, index: dialog.index,
      pushed: source.commits.filter(\.pushed).count, upstream: source.upstream, edited: dialog.edited))
    HStack(spacing: 6) {
      ForEach(Array(tags.enumerated()), id: \.offset) { _, tag in
        Label(tag.text, systemImage: Self.symbol(tag.icon)).font(Theme.small).lineLimit(1)
          .foregroundStyle(Self.tint(tag.tone))
          .padding(.horizontal, 8).padding(.vertical, 3).background(Theme.chipSoft, in: Capsule())
      }
      Spacer(minLength: 0)
    }
    .padding(.horizontal, 20).padding(.bottom, 10)
  }

  static func symbol(_ icon: String) -> String {
    switch icon {
    case "merge": "arrow.triangle.merge"
    case "edit": "pencil"
    case "trash": "trash"
    case "file": "doc.text"
    case "warn": "exclamationmark.triangle"
    case "sync": "arrow.triangle.2.circlepath"
    case "cloud": "icloud"
    default: "checkmark.circle"
    }
  }

  static func tint(_ tone: Tone) -> Color {
    switch tone {
    case .warn: Theme.failing
    case .squash: Theme.merged
    case .reword: Theme.moved
    case .neutral: Theme.secondary
    }
  }
}
