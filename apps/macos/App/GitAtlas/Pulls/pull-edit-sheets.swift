import GitAtlasKit
import SwiftUI

// Changing a pull request: its title and description, its labels and who is asked to review. Each sheet closes once GitHub
// accepted the change; a refusal stays on it, in GitHub's own words.
private struct EditSheet<Content: View, Buttons: View>: View {
  let github: GitHubModel
  let key: String
  let title: String
  @ViewBuilder let content: Content
  @ViewBuilder let buttons: Buttons

  var body: some View {
    DialogFrame(title: title, note: github.writeErrors[key] ?? "", noteIsError: true) {
      VStack(alignment: .leading, spacing: 10) { content }.padding(.horizontal, 20).padding(.bottom, 12).frame(maxWidth: .infinity, alignment: .leading)
    } buttons: {
      if github.writing { ProgressView().controlSize(.small) }
      buttons.disabled(github.writing)
    }
    .onAppear { github.writeErrors[key] = nil }
  }
}

struct EditTextSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  @State private var title = ""
  @State private var text = ""
  @Environment(\.dismiss) private var dismiss

  // Only what was changed is sent, so that a field nobody touched cannot overwrite somebody else's edit of it.
  private var edit: PullEdit {
    let new = title.trimmingCharacters(in: .whitespaces)
    return PullEdit(title: new == actions.title.trimmingCharacters(in: .whitespaces) ? nil : new, body: text == actions.body ? nil : text)
  }

  var body: some View {
    EditSheet(github: github, key: "\(repo)#\(number)", title: "Edit \(repo) #\(number)") {
      TextField("Title", text: $title).textFieldStyle(.roundedBorder)
      Text("Description (markdown)").font(Theme.small).foregroundStyle(Theme.secondary)
      TextEditor(text: $text).font(.system(size: 12, design: .monospaced)).frame(height: 240)
        .scrollContentBackground(.hidden).padding(6).background(.quinary, in: RoundedRectangle(cornerRadius: 6))
    } buttons: {
      Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Save") { save() }.buttonStyle(.borderedProminent).disabled(title.trimmingCharacters(in: .whitespaces).isEmpty)
    }
    .frame(width: 620)
    .onAppear { title = actions.title; text = actions.body }
  }

  private func save() {
    let edit = edit
    guard edit != PullEdit() else { return dismiss() }
    Task { if await github.write(repo: repo, number: number, { try await editPull($0, repo: repo, number: number, edit: edit) }) { dismiss() } }
  }
}

struct LabelsSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  @State private var chosen: Set<String> = []
  @Environment(\.dismiss) private var dismiss

  var body: some View {
    EditSheet(github: github, key: "\(repo)#\(number)", title: "Labels of \(repo) #\(number)") {
      if actions.repoLabels.isEmpty { Text("This repository has no labels.").foregroundStyle(Theme.secondary) }
      ScrollView { LabelChips(labels: actions.repoLabels, chosen: $chosen).frame(maxWidth: .infinity, alignment: .leading) }.frame(height: 150)
    } buttons: {
      Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Apply") { apply() }.buttonStyle(.borderedProminent)
    }
    .frame(width: 480)
    .onAppear { chosen = Set(actions.labels) }
  }

  // Only the difference, so that a label somebody else set in the meantime is left alone.
  private func apply() {
    let before = Set(actions.labels)
    let added = actions.repoLabels.map(\.name).filter { chosen.contains($0) && !before.contains($0) }
    let removed = actions.labels.filter { !chosen.contains($0) }
    guard !added.isEmpty || !removed.isEmpty else { return dismiss() }
    Task {
      let done = await github.write(repo: repo, number: number) { client in
        if !added.isEmpty { try await addLabels(client, repo: repo, number: number, labels: added) }
        for label in removed { try await removeLabel(client, repo: repo, number: number, label: label) }
      }
      if done { dismiss() }
    }
  }
}

struct ReviewersSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  @State private var names = ""
  @Environment(\.dismiss) private var dismiss

  private var key: String { "\(repo)#\(number)" }
  // Read live, so that taking a request back removes its line.
  private var waiting: [String] { github.pullActions[key]?.reviewers ?? [] }

  var body: some View {
    EditSheet(github: github, key: key, title: "Reviewers of \(repo) #\(number)") {
      TextField("Ask for a review from: user names, separated by commas", text: $names).textFieldStyle(.roundedBorder)
      if !waiting.isEmpty {
        Text("Still waited for").font(Theme.small).foregroundStyle(Theme.secondary)
        ForEach(waiting, id: \.self) { login in
          HStack {
            Text(login)
            Spacer()
            Button("Take Back") { Task { await github.write(repo: repo, number: number) { try await removeReviewers($0, repo: repo, number: number, logins: [login]) } } }
              .controlSize(.small)
          }
        }
      }
    } buttons: {
      Button("Close") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Request Review") { request() }.buttonStyle(.borderedProminent).disabled(typedNames(names).isEmpty)
    }
    .frame(width: 480)
  }

  private func request() {
    let logins = typedNames(names)
    Task { if await github.write(repo: repo, number: number, { try await requestReviewers($0, repo: repo, number: number, logins: logins) }) { dismiss() } }
  }
}
