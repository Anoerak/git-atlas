import GitAtlasKit
import SwiftUI

private func symbol(_ action: RebaseAction) -> String {
  switch action {
  case .pick: "checkmark.circle"
  case .reword: "pencil"
  case .edit: "stop.circle"
  case .squash, .fixup: "arrow.triangle.merge"
  case .drop: "trash"
  }
}

struct RebaseRowView: View {
  let repo: RepoModel
  let row: RowModel
  let commit: RebaseCommit
  let plan: RebasePlan
  @State private var editing = false

  var body: some View {
    HStack(spacing: 10) {
      if let action = row.action { picker(action) } else { Text("Skipped").font(Theme.small).foregroundStyle(Theme.muted).frame(width: 96, alignment: .leading) }
      VStack(alignment: .leading, spacing: 1) {
        Text(row.subject).font(Theme.base).lineLimit(1)
          .strikethrough(row.action == .drop).foregroundStyle(row.kind == .locked || row.action == .drop ? Theme.muted : Theme.text)
        if let note = row.note {
          Text(note).font(Theme.small).lineLimit(1).foregroundStyle(row.warn ? Theme.failing : Theme.secondary)
        } else {
          Text("\(commit.files) \(commit.files == 1 ? "file" : "files")  +\(commit.additions) −\(commit.deletions)").font(Theme.small).foregroundStyle(Theme.faint)
        }
      }
      Spacer(minLength: 8)
      if commit.pushed { Image(systemName: "icloud").foregroundStyle(Theme.secondary).help("Already on the upstream branch, so changing it needs a force push") }
      if row.action == .reword || row.joinUp {
        Button { editing = true } label: { Image(systemName: "text.cursor") }
          .buttonStyle(.borderless).help(row.edited ? "Edit the new message" : "Write a new message")
          .accessibilityLabel("Edit message of \(row.subject)")
          .popover(isPresented: $editing) { RebaseMessageEditor(repo: repo, commit: commit, plan: plan) }
      }
      statusIcon
      Text(shortHash(commit.hash)).font(Theme.mono).foregroundStyle(Theme.muted)
    }
    .padding(.vertical, 3)
    .accessibilityElement(children: .contain)
  }

  private func picker(_ current: RebaseAction) -> some View {
    Menu {
      ForEach(actionList, id: \.action) { info in
        Button { repo.editRebase { $0.setting(info.action, for: row.hash) } } label: { Label("\(info.label)   \(info.hint)", systemImage: symbol(info.action)) }
      }
    } label: {
      Label(actionInfo(current).label, systemImage: symbol(current)).font(Theme.base)
    }
    .menuStyle(.borderlessButton).frame(width: 96, alignment: .leading)
    .help(actionInfo(current).hint).accessibilityLabel("Action for \(row.subject): \(actionInfo(current).label)")
  }

  @ViewBuilder private var statusIcon: some View {
    switch row.status {
    case .ok: Image(systemName: "checkmark").foregroundStyle(Theme.passing).help("Applies cleanly").accessibilityLabel("Applies cleanly")
    case .warn: Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(Theme.failing).help(row.note ?? "").accessibilityLabel("Would conflict")
    case .none: EmptyView()
    }
  }
}

// A subject and a description, as git shows them; empty or unchanged text takes the edit back.
private struct RebaseMessageEditor: View {
  let repo: RepoModel
  let commit: RebaseCommit
  let plan: RebasePlan
  @State private var parts = MessageParts(subject: "", description: "")

  var body: some View {
    VStack(alignment: .leading, spacing: 8) {
      Text("Message").font(.headline)
      TextField("Subject", text: $parts.subject).textFieldStyle(.roundedBorder).onSubmit(save)
      TextEditor(text: $parts.description).font(Theme.base).frame(height: 110)
        .overlay(RoundedRectangle(cornerRadius: 5).stroke(Theme.chip))
      HStack {
        Button("Use the original") {
          parts = splitMessage(messageOf(commit))
          repo.editRebase { $0.setting(message: nil, for: commit.hash) }
        }
        Spacer()
        Button("Save", action: save).keyboardShortcut(.defaultAction)
      }
    }
    .padding(14).frame(width: 380)
    .onAppear { parts = splitMessage(plan.messages[commit.hash] ?? messageOf(commit)) }
  }

  private func save() {
    let text = composeMessage(parts, fallbackSubject: commit.subject)
    repo.editRebase { $0.setting(message: text == messageOf(commit) ? nil : text, for: commit.hash) }
  }
}
