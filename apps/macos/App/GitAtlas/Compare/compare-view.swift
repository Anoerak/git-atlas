import GitAtlasKit
import SwiftUI

// Two refs side by side: what each has that the other does not, the files that differ, and what a merge would do.
struct CompareView: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel

  private var state: CompareState { repo.compareState }

  var body: some View {
    VStack(spacing: 0) {
      header
      Divider()
      content
    }
    .toolbar {
      SyncToolbar(repo: repo, words: app.toolbarRoom.words)
      ToolbarItem(placement: .primaryAction) { ToolsMenu(repo: repo, words: app.toolbarRoom.words).id(app.toolbarRoom.words) }
    }
    .task { if state.data == nil && state.base != nil && state.target != nil { await repo.runCompare() } }
  }

  private var header: some View {
    VStack(alignment: .leading, spacing: 8) {
      HStack(spacing: 10) {
        RefPicker(title: String(localized: "Base"), value: state.base, refs: repo.refs) { name in Task { await repo.openCompare(base: name, target: nil) } }
        Button { Task { await repo.swapCompare() } } label: { Image(systemName: "arrow.left.arrow.right") }.accessibilityLabel("Swap the two sides")
          .buttonStyle(.borderless).help("Swap the two refs").disabled(state.base == nil || state.target == nil)
        RefPicker(title: String(localized: "Compare"), value: state.target, refs: repo.refs) { name in Task { await repo.openCompare(base: nil, target: name) } }
        Spacer(minLength: 8)
        if state.loading { ProgressView().controlSize(.small) }
        Picker("Files", selection: Binding(get: { state.mode }, set: { mode in Task { await repo.openCompare(base: nil, target: nil, mode: mode) } })) {
          ForEach(CompareMode.allCases, id: \.self) { Text($0.label).tag($0) }
        }
        .pickerStyle(.segmented).labelsHidden().fixedSize().help(state.mode.note)
      }
      if let preview = state.preview, let banner = mergeBanner(preview) { MergeBannerView(banner: banner, conflicts: preview.conflicts) }
    }
    .padding(.horizontal, 14).padding(.vertical, 10)
  }

  @ViewBuilder
  private var content: some View {
    if let failure = state.failure {
      Message(title: String(localized: "These refs cannot be compared"), text: failure)
    } else if let data = state.data {
      CompareBody(repo: repo, data: data, conflicts: state.preview?.conflicts ?? [])
    } else if state.base == nil || state.target == nil {
      Message(title: String(localized: "Choose two refs"), text: String(localized: "Pick a base and a branch, tag or commit to compare with it. Right-click a branch and choose Compare to start from there."))
    } else {
      Color.clear
    }
  }
}

private struct Message: View {
  let title: String
  let text: String

  var body: some View {
    VStack(spacing: 6) {
      Text(title).font(.system(size: 14, weight: .semibold)).foregroundStyle(Theme.strong)
      Text(text).font(Theme.base).foregroundStyle(Theme.secondary).multilineTextAlignment(.center).frame(maxWidth: 420)
    }
    .frame(maxWidth: .infinity, maxHeight: .infinity)
  }
}
