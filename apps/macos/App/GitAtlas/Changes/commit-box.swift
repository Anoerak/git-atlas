import GitAtlasKit
import SwiftUI

// A glass card floating over the bottom of the list: the message, how many files it commits, and Amend.
// With the diff panel open the list is short, so the card would sit in the middle of the screen over the rows: it is then a flat bar
// docked under the list instead.
// A merge or rebase in progress replaces the message and the button.
struct CommitBox: View {
  @Bindable var repo: RepoModel
  var docked = false
  @Environment(AppModel.self) private var app

  private var stagedCount: Int { repo.status?.staged.count ?? 0 }
  private var blank: Bool { repo.message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
  private var canCommit: Bool { repo.running == nil && (repo.amend || (stagedCount > 0 && !blank)) }

  var body: some View {
    if docked {
      content
        .padding(12)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.bar)
        .overlay(alignment: .top) { Divider() }
    } else {
      content
        .padding(16)
        .frame(maxWidth: 620, alignment: .leading)
        .glassEffect(.regular, in: RoundedRectangle(cornerRadius: 24))
        .padding(.horizontal, 16).padding(.bottom, 14)
        .frame(maxWidth: .infinity)
    }
  }

  private var content: some View {
    VStack(alignment: .leading, spacing: 10) {
      if !repo.stagedSecrets.isEmpty { SecretWarning(repo: repo) }
      if let operation = repo.status?.operation {
        OperationNote(operation: operation, status: repo.status)
      } else {
        messageBox
        footer
      }
      if let failure = repo.actionFailure { FailureNote(failure: failure) }
    }
  }

  private var messageBox: some View {
    CommitMessageField(text: $repo.message, size: 13, wantsFocus: Bindable(app).wantsCommitBox).frame(height: docked ? 54 : 66)
      .padding(8)
      .background(Theme.field, in: RoundedRectangle(cornerRadius: 10))
      .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(Theme.chip))
  }

  private var footer: some View {
    HStack(spacing: 12) {
      VStack(alignment: .leading, spacing: 5) {
        Text("Committing to \(repo.status?.branch ?? "a detached HEAD")").font(.system(size: 11)).foregroundStyle(.secondary)
        if let head = repo.status?.headHash {
          Toggle("Amend previous commit (\(shortHash(head)))", isOn: Binding(get: { repo.amend }, set: { on in Task { await repo.setAmend(on) } }))
            .toggleStyle(.checkbox).font(.system(size: 12))
        }
      }
      Spacer(minLength: 8)
      if let running = repo.running { ProgressView().controlSize(.small); Text("\(running)…").foregroundStyle(.secondary) }
      WriteMessageButton(repo: repo)
      Button { Task { await repo.commit() } } label: {
        Label(repo.amend ? "Amend commit" : "Commit \(stagedCount) staged", systemImage: "checkmark")
      }
      .buttonStyle(.glassProminent).controlSize(.large).tint(Theme.accent)
      .disabled(!canCommit).keyboardShortcut(.return, modifiers: .command)
    }
  }
}

struct OperationNote: View {
  let operation: OperationKind
  let status: StatusData?

  private var title: String {
    switch operation {
    case .merge: String(localized: "A merge is in progress")
    case .rebase: String(localized: "A rebase is in progress")
    case .cherryPick: String(localized: "A cherry-pick is in progress")
    case .revert: String(localized: "A revert is in progress")
    }
  }

  private var detail: String {
    let files = status?.conflicted.count ?? 0
    var text = files == 0 ? String(localized: "No file is in conflict.") : String(localized: "\(files) files in conflict. Resolve them in your editor, then stage them.")
    if let rebase = status?.rebase, rebase.total > 0 { text = String(localized: "Step \(rebase.step) of \(rebase.total), onto \(rebase.onto). ") + text }
    return text
  }

  var body: some View {
    VStack(alignment: .leading, spacing: 6) {
      Text(title).font(.system(size: 13, weight: .semibold)).foregroundStyle(Theme.running)
      Text(detail).foregroundStyle(.secondary).lineSpacing(2)
    }
  }
}

struct FailureNote: View {
  let failure: ActionFailure

  var body: some View {
    VStack(alignment: .leading, spacing: 6) {
      Text(failure.message).foregroundStyle(Theme.failing).lineSpacing(2).textSelection(.enabled)
      if let output = failure.output {
        ScrollView { Text(output).font(.system(size: 11, design: .monospaced)).foregroundStyle(.secondary).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading) }
          .frame(maxHeight: 140).padding(8)
          .background(Theme.field, in: RoundedRectangle(cornerRadius: 10))
      }
    }
  }
}
