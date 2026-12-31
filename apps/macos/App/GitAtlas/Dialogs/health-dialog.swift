import GitAtlasKit
import SwiftUI

// Finished and abandoned branches, oldest first, to delete together.
struct HealthDialogView: View {
  let repo: RepoModel

  private var dialog: HealthDialog { repo.healthDialog ?? HealthDialog() }
  private var data: HealthData? { dialog.data }
  private var rows: [HealthBranch] { data.map { visibleBranches($0.branches, dialog.view) } ?? [] }
  private var ticked: [HealthBranch] { data.map { tickedBranches($0.branches, dialog.view, selected: dialog.selected) } ?? [] }

  var body: some View {
    DialogFrame(title: "Branch health", subtitle: subtitle, note: dialog.view.kind == .remote ? remoteNote : localNote) {
      VStack(spacing: 0) {
        controls
        Divider()
        list
      }
    } buttons: {
      Button("Close") { repo.healthDialog = nil }.keyboardShortcut(.cancelAction)
      Button(role: .destructive) { Task { await repo.deleteTicked() } } label: { Label(ticked.isEmpty ? "Delete" : "Delete \(ticked.count)", systemImage: "trash") }
        .buttonStyle(.borderedProminent).tint(Theme.failing)
        .disabled(ticked.isEmpty || repo.running != nil).help(deleteHelp)
    }
    .frame(width: 780, height: 580)
  }

  private let localNote = "Branches that are checked out, main or release branches cannot be ticked. Git Atlas asks once before it deletes."
  private let remoteNote = "Deleting a remote branch removes it on the remote for everyone. Git Atlas asks once before it does."

  private var subtitle: String {
    guard let data else { return "" }
    return data.base != nil ? "Find finished and abandoned branches, oldest first, and delete them together."
      : "No main branch was found, so nothing can be called merged. Choose a branch to compare with."
  }

  private var deleteHelp: String {
    if ticked.isEmpty { return String(localized: "Tick the branches to delete") }
    let unmerged = ticked.filter { !$0.merged }.count
    if unmerged == 0 { return String(localized: "Delete the ticked branches") }
    let base = data?.base ?? String(localized: "the main branch")
    return unmerged == 1 ? String(localized: "\(unmerged) of them has commits that \(base) does not have") : String(localized: "\(unmerged) of them have commits that \(base) does not have")
  }

  private func set(_ edit: (inout HealthDialog) -> Void) {
    guard var next = repo.healthDialog else { return }
    edit(&next)
    repo.healthDialog = next
  }

  private var controls: some View {
    VStack(spacing: 8) {
      HStack(spacing: 10) {
        Picker("Kind", selection: Binding(get: { dialog.view.kind }, set: { kind in set { $0.view.kind = kind } })) {
          ForEach([HealthKind.branch, .remote], id: \.self) { Text("\($0 == .branch ? "Branches" : "Remote") \(count($0))").tag($0) }
        }
        .pickerStyle(.segmented).labelsHidden().fixedSize()
        TextField("Filter by name", text: Binding(get: { dialog.view.query }, set: { text in set { $0.view.query = text } })).textFieldStyle(.roundedBorder)
        BasePicker(repo: repo, base: data?.base)
      }
      HStack {
        Picker("Show", selection: Binding(get: { dialog.view.filter }, set: { filter in set { $0.view.filter = filter } })) {
          ForEach(HealthFilter.allCases, id: \.self) { Text("\($0.label) \(filterCount($0))").tag($0).help($0.tip) }
        }
        .pickerStyle(.segmented).labelsHidden().fixedSize()
        Spacer()
      }
    }
    .padding(.horizontal, 20).padding(.vertical, 10)
  }

  private func count(_ kind: HealthKind) -> String { data.map { "\($0.branches.filter { $0.kind == kind }.count)" } ?? "" }

  private func filterCount(_ filter: HealthFilter) -> String {
    guard let data else { return "" }
    return "\(countFilters(data.branches.filter { $0.kind == dialog.view.kind })[filter] ?? 0)"
  }

  @ViewBuilder
  private var list: some View {
    if let failure = dialog.failure {
      Text(failure).foregroundStyle(Theme.failing).padding(20).frame(maxWidth: .infinity, maxHeight: .infinity)
    } else if let data {
      let deletable = rows.filter(\.isDeletable)
      HStack(spacing: 10) {
        Toggle("Select all", isOn: Binding(get: { !deletable.isEmpty && ticked.count == deletable.count }, set: { on in
          set { next in
            if on { next.selected.formUnion(deletable.map(\.fullName)) } else { next.selected.subtract(deletable.map(\.fullName)) }
          }
        }))
        .toggleStyle(.checkbox).labelsHidden().disabled(deletable.isEmpty)
        Text("\(Format.plural(rows.count, "branch").replacingOccurrences(of: "branchs", with: "branches")) in view").font(Theme.small).foregroundStyle(Theme.muted)
        Spacer()
      }
      .padding(.horizontal, 20).padding(.vertical, 5).background(.bar)
      ScrollView {
        LazyVStack(spacing: 0) {
          if rows.isEmpty { Text("No branches match.").foregroundStyle(Theme.muted).padding(20) }
          ForEach(rows) { branch in
            HealthRow(branch: branch, base: data.base ?? "the main branch", ticked: dialog.selected.contains(branch.fullName)) { on in
              set { if on { $0.selected.insert(branch.fullName) } else { $0.selected.remove(branch.fullName) } }
            }
            Divider().padding(.leading, 20)
          }
        }
      }
    } else {
      ProgressView().controlSize(.small).frame(maxWidth: .infinity, maxHeight: .infinity)
    }
  }
}

private struct BasePicker: View {
  let repo: RepoModel
  let base: String?

  var body: some View {
    Menu {
      Button("Automatic") { Task { await repo.chooseHealthBase(nil) } }
      if let refs = repo.refs {
        Section("Branches") { ForEach(refs.branches, id: \.fullName) { ref in Button(ref.name) { Task { await repo.chooseHealthBase(ref.name) } } } }
        if !refs.remotes.isEmpty { Section("Remote branches") { ForEach(refs.remotes, id: \.fullName) { ref in Button(ref.name) { Task { await repo.chooseHealthBase(ref.name) } } } } }
      }
    } label: {
      HStack(spacing: 5) {
        Text("Compared with").foregroundStyle(Theme.muted)
        Text(base ?? "none").font(Theme.mono).foregroundStyle(Theme.strong)
      }
      .font(Theme.small)
    }
    .menuStyle(.button).fixedSize().help("The branch the others are compared with")
  }
}
