import GitAtlasKit
import SwiftUI

// The same message, amend and commit as the window's commit box: a column of its own, headed like the list beside it.
struct NotchCommitBox: View {
  @Bindable var repo: RepoModel
  var wantsFocus: Binding<Bool>

  private var stagedCount: Int { repo.status?.staged.count ?? 0 }
  private var blank: Bool { repo.message.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
  private var canCommit: Bool { repo.running == nil && (repo.amend || (stagedCount > 0 && !blank)) }

  private var why: String? {
    if canCommit || repo.running != nil { return nil }
    if stagedCount == 0 { return String(localized: "Stage at least one file to commit.") }
    return String(localized: "Write a commit message.")
  }

  var body: some View {
    VStack(alignment: .leading, spacing: 10) {
      NotchColumnHeader(title: String(localized: "Commit to \(repo.status?.branch ?? "a detached HEAD")")) {}.padding(.horizontal, 0)
      if let operation = repo.status?.operation {
        OperationNote(operation: operation, status: repo.status)
      } else {
        message
        HStack { amend; Spacer(minLength: 4); WriteMessageButton(repo: repo) }
        commit
      }
      if let failure = repo.actionFailure { FailureNote(failure: failure) }
      Spacer(minLength: 0)
    }
    .padding(.horizontal, 12).padding(.bottom, 10)
  }

  private var message: some View {
    CommitMessageField(text: $repo.message, size: 12.5, placeholder: Theme.faint, wantsFocus: wantsFocus)
      .padding(.horizontal, 5).padding(.vertical, 6).frame(maxWidth: .infinity, minHeight: 96, maxHeight: 130)
      .background(Theme.ink(0.06), in: RoundedRectangle(cornerRadius: 10))
      .overlay(RoundedRectangle(cornerRadius: 10).strokeBorder(Theme.ink(0.1)))
  }

  @ViewBuilder private var amend: some View {
    if let head = repo.status?.headHash {
      Toggle("Amend previous commit (\(shortHash(head)))", isOn: Binding(get: { repo.amend }, set: { on in Task { await repo.setAmend(on) } }))
        .toggleStyle(.checkbox).font(.system(size: 12)).help("Add the staged files to the last commit instead of making a new one")
    }
  }

  private var commit: some View {
    VStack(alignment: .leading, spacing: 6) {
      Button { Task { await repo.commit() } } label: {
        HStack(spacing: 6) {
          if let running = repo.running { ProgressView().controlSize(.small); Text("\(running)…") } else { Image(systemName: "checkmark"); Text(repo.amend ? "Amend commit" : "Commit \(stagedCount) staged") }
        }
        .frame(maxWidth: .infinity)
      }
      .buttonStyle(.glassProminent).tint(Theme.accent).controlSize(.large).disabled(!canCommit).keyboardShortcut(.return, modifiers: .command)
      .help(why ?? String(localized: "Commit with the message above (⌘↵)"))
      if let why { Text(why).font(.system(size: 11)).foregroundStyle(Theme.faint) }
    }
  }
}
