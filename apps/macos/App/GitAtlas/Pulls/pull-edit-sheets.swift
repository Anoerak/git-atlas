import GitAtlasKit
import SwiftUI

// Changing a pull request: its title and description, its labels, people and milestone, and a comment. Each sheet closes once
// GitHub accepted the change; a refusal stays on it, in GitHub's own words.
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
      ScrollView { ChoiceChips(chips: actions.repoLabels.map { Chip(name: $0.name, help: $0.description) }, chosen: $chosen).frame(maxWidth: .infinity, alignment: .leading) }.frame(height: 150)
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

struct AssigneesSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  @State private var chosen: Set<String> = []
  @State private var names = ""
  @Environment(\.dismiss) private var dismiss

  // Someone assigned who is beyond the first fifty GitHub lists is still here, so that they can be taken off.
  private var people: [String] { actions.assignees.filter { !actions.assignable.contains($0) } + actions.assignable }

  var body: some View {
    EditSheet(github: github, key: "\(repo)#\(number)", title: "Assignees of \(repo) #\(number)") {
      ScrollView { ChoiceChips(chips: people.map { Chip(name: $0) }, chosen: $chosen).frame(maxWidth: .infinity, alignment: .leading) }.frame(height: 150)
      TextField("Others, by user name, separated by commas", text: $names).textFieldStyle(.roundedBorder)
    } buttons: {
      Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Apply") { apply() }.buttonStyle(.borderedProminent)
    }
    .frame(width: 480)
    .onAppear { chosen = Set(actions.assignees) }
  }

  private func apply() {
    let before = actions.assignees
    let added = people.filter { chosen.contains($0) && !before.contains($0) } + typedNames(names).filter { !before.contains($0) }
    let removed = before.filter { !chosen.contains($0) }
    guard !added.isEmpty || !removed.isEmpty else { return dismiss() }
    Task {
      let done = await github.write(repo: repo, number: number) { client in
        // Taken off first: GitHub caps how many can be assigned at once.
        if !removed.isEmpty { try await removeAssignees(client, repo: repo, number: number, logins: removed) }
        if !added.isEmpty { try await addAssignees(client, repo: repo, number: number, logins: added) }
      }
      if done { dismiss() }
    }
  }
}

struct MilestoneSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  // 0 is no milestone: GitHub numbers them from 1.
  @State private var chosen = 0
  @Environment(\.dismiss) private var dismiss

  // The one that is set stays in the list when it has since been closed.
  private var choices: [RepoChoices.Milestone] {
    guard let set = actions.milestone, !actions.milestones.contains(where: { $0.number == set.number }) else { return actions.milestones }
    return [set] + actions.milestones
  }

  var body: some View {
    EditSheet(github: github, key: "\(repo)#\(number)", title: "Milestone of \(repo) #\(number)") {
      Picker("Milestone", selection: $chosen) {
        Text("None").tag(0)
        ForEach(choices, id: \.number) { Text($0.title).tag($0.number) }
      }
    } buttons: {
      Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Apply") { apply() }.buttonStyle(.borderedProminent)
    }
    .frame(width: 420)
    .onAppear { chosen = actions.milestone?.number ?? 0 }
  }

  private func apply() {
    let number = number, repo = repo, milestone = chosen == 0 ? nil : chosen
    guard milestone != actions.milestone?.number else { return dismiss() }
    Task { if await github.write(repo: repo, number: number, { try await setMilestone($0, repo: repo, number: number, milestone: milestone) }) { dismiss() } }
  }
}

struct EditCommentSheet: View {
  let github: GitHubModel
  let request: CommentRequest
  @State private var text = ""
  @Environment(\.dismiss) private var dismiss

  var body: some View {
    EditSheet(github: github, key: "\(request.repo)#\(request.number)", title: "Edit comment") {
      TextEditor(text: $text).font(.system(size: 12, design: .monospaced)).frame(height: 200)
        .scrollContentBackground(.hidden).padding(6).background(.quinary, in: RoundedRectangle(cornerRadius: 6))
    } buttons: {
      Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
      Button("Save") { save() }.buttonStyle(.borderedProminent).disabled(text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
    }
    .frame(width: 560)
    .onAppear { text = request.access.body }
  }

  private func save() {
    let request = request, text = text
    guard text != request.access.body else { return dismiss() }
    Task {
      let done = await github.write(repo: request.repo, number: request.number) {
        try await editComment($0, id: request.id, inThread: request.access.inThread, text: text)
      }
      if done { dismiss() }
    }
  }
}
