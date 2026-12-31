import GitAtlasKit
import SwiftUI

// Under the conversation: the comment box, and the review and merge sheets.
struct PullActionsBar: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  @State private var reviewing: Opened?
  @State private var merging: Opened?
  @State private var editing: Edit?
  @State private var closing = false
  @FocusState private var typing: Bool

  // What could be done when the sheet was opened: its commit is the one that was looked at.
  private struct Opened: Identifiable {
    let id = UUID()
    let actions: PullActions
  }

  private enum Kind { case text, labels, reviewers, assignees, milestone, projects }
  private struct Edit: Identifiable {
    let id = UUID()
    let kind: Kind
    let actions: PullActions
  }

  private var key: String { "\(repo)#\(number)" }

  var body: some View {
    let actions = github.pullActions[key]
    let thread = github.replyTargets[key]
    let slot = thread ?? key
    let text = github.commentDrafts[slot] ?? ""
    VStack(alignment: .leading, spacing: 6) {
      if let problem = github.writeErrors[key] { Text(problem).foregroundStyle(Theme.failing).textSelection(.enabled) }
      if let thread {
        HStack(spacing: 8) {
          Text("Replying to \(place(of: thread))").foregroundStyle(Theme.dim).lineLimit(1).truncationMode(.head)
          Button("Cancel") { github.replyTargets[key] = nil }.buttonStyle(.link)
        }
      }
      HStack(alignment: .bottom, spacing: 8) {
        TextField(thread == nil ? "Leave a comment" : "Write a reply", text: Binding(get: { text }, set: { github.commentDrafts[slot] = $0 }), axis: .vertical)
          .lineLimit(1...6).textFieldStyle(.roundedBorder).focused($typing)
        Button(thread == nil ? "Comment" : "Reply") { Task { await github.sendComment(repo: repo, number: number) } }
          .keyboardShortcut(.return, modifiers: .command)
          .disabled(github.writing || text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        if let actions, !actions.reviewEvents.isEmpty { Button("Review…") { reviewing = Opened(actions: actions) }.disabled(github.writing) }
        if let actions, actions.canMerge || actions.canDisableAutoMerge || actions.canEnableAutoMerge {
          Button(actions.autoMerge == nil ? "Merge…" : "Auto-merge on…") { merging = Opened(actions: actions) }.disabled(github.writing)
        }
        if let actions, actions.canUpdate || actions.canTriage || actions.canEditReviewers { editMenu(actions) }
        if github.writing { ProgressView().controlSize(.small) }
      }
    }
    .font(.system(size: 12))
    .padding(.horizontal, 12).padding(.vertical, 8)
    .background(Theme.bar)
    .onChange(of: thread) { if thread != nil { typing = true } }
    .sheet(item: $reviewing) { ReviewSheet(github: github, repo: repo, number: number, actions: $0.actions) }
    .sheet(item: $merging) { MergeSheet(github: github, repo: repo, number: number, actions: $0.actions) }
    .sheet(item: $editing) { edit in
      switch edit.kind {
      case .text: EditTextSheet(github: github, repo: repo, number: number, actions: edit.actions)
      case .labels: LabelsSheet(github: github, repo: repo, number: number, actions: edit.actions)
      case .reviewers: ReviewersSheet(github: github, repo: repo, number: number)
      case .assignees: AssigneesSheet(github: github, repo: repo, number: number, actions: edit.actions)
      case .milestone: MilestoneSheet(github: github, repo: repo, number: number, actions: edit.actions)
      case .projects: ProjectsSheet(github: github, repo: repo, number: number)
      }
    }
    .confirmationDialog("Close pull request #\(String(number))?", isPresented: $closing) {
      Button("Close Pull Request", role: .destructive) { setOpen(false) }
    } message: {
      Text("It cannot be merged until it is reopened.")
    }
  }

  private func editMenu(_ actions: PullActions) -> some View {
    Menu("Edit") {
      if actions.canUpdate { Button("Title and Description…") { editing = Edit(kind: .text, actions: actions) } }
      if actions.canEditLabels { Button("Labels…") { editing = Edit(kind: .labels, actions: actions) } }
      if actions.canEditReviewers { Button("Reviewers…") { editing = Edit(kind: .reviewers, actions: actions) } }
      if actions.canTriage {
        Button("Assignees…") { editing = Edit(kind: .assignees, actions: actions) }
        Button("Milestone…") { editing = Edit(kind: .milestone, actions: actions) }
        Button("Projects…") { editing = Edit(kind: .projects, actions: actions) }
      }
      if actions.canChangeState {
        Divider()
        if actions.isOpen {
          Button(actions.isDraft ? "Ready for Review" : "Convert to Draft") {
            Task { await github.write(repo: repo, number: number) { try await setDraft($0, nodeId: actions.nodeId, draft: !actions.isDraft) } }
          }
          Button("Close Pull Request…") { closing = true }
        } else {
          Button("Reopen Pull Request") { setOpen(true) }
        }
      }
    }
    .fixedSize()
    .disabled(github.writing)
  }

  private func setOpen(_ open: Bool) {
    Task { await github.write(repo: repo, number: number) { try await editPull($0, repo: repo, number: number, edit: PullEdit(open: open)) } }
  }

  private func place(of thread: String) -> String {
    guard let found = github.conversation(repo: repo, number: number)?.threads.first(where: { $0.id == thread }) else { return String(localized: "a thread") }
    return found.line.map { "\(found.path):\($0)" } ?? found.path
  }
}

private struct ReviewSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  @State private var event = ReviewEvent.comment
  @Environment(\.dismiss) private var dismiss

  private var slot: String { "review:\(repo)#\(number)" }
  private var text: String { github.commentDrafts[slot] ?? "" }

  var body: some View {
    VStack(alignment: .leading, spacing: 10) {
      Text("Review \(repo) #\(String(number))").font(.headline)
      Picker("Review", selection: $event) {
        ForEach(actions.reviewEvents, id: \.self) { Text($0.label).tag($0) }
      }
      .pickerStyle(.radioGroup).labelsHidden()
      TextEditor(text: Binding(get: { text }, set: { github.commentDrafts[slot] = $0 })).frame(minHeight: 120).border(.separator)
      if let problem = github.writeErrors["\(repo)#\(number)"] { Text(problem).foregroundStyle(Theme.failing) }
      HStack {
        if github.writing { ProgressView().controlSize(.small) }
        Spacer()
        Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
        Button("Submit Review") { submit() }
          .disabled(github.writing || (event.needsText && text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty))
      }
    }
    .padding(16).frame(width: 440)
    .onAppear { github.writeErrors["\(repo)#\(number)"] = nil }
  }

  private func submit() {
    let (event, text, head, slot) = (event, text, actions.head, slot)
    Task {
      let sent = await github.write(repo: repo, number: number) { try await submitReview($0, repo: repo, number: number, event: event, text: text, head: head) }
      guard sent else { return }
      github.commentDrafts[slot] = nil
      dismiss()
    }
  }
}

// The sheet is the confirmation of a merge: it names what goes where, and Return does not press the button.
private struct MergeSheet: View {
  let github: GitHubModel
  let repo: String
  let number: Int
  let actions: PullActions
  @AppStorage("mergeMethod", store: AppDefaults.store) private var last = ""
  @State private var chosen: MergeMethod?
  @State private var title = ""
  @State private var message = ""
  @Environment(\.dismiss) private var dismiss

  private var method: MergeMethod { chosen ?? actions.methods.first { $0.rawValue == last } ?? actions.methods.first ?? .merge }

  private var request: MergeRequest {
    let title = title.trimmingCharacters(in: .whitespaces)
    let message = message.trimmingCharacters(in: .whitespacesAndNewlines)
    return MergeRequest(method: method, title: title.isEmpty ? nil : title, message: message.isEmpty ? nil : message, head: actions.head)
  }

  var body: some View {
    let conversation = github.conversation(repo: repo, number: number)
    VStack(alignment: .leading, spacing: 10) {
      Text("Merge \(repo) #\(String(number))").font(.headline)
      if let conversation { Text("\(conversation.branch) into \(conversation.base), at commit \(String(actions.head.prefix(7)))").foregroundStyle(Theme.dim) }
      if let on = actions.autoMerge {
        Text("Auto-merge is on (\(on.label.lowercased())): GitHub merges when the branch's rules are met.")
      }
      if actions.canMerge || actions.canEnableAutoMerge {
        Picker("Method", selection: Binding(get: { method }, set: { chosen = $0 })) {
          ForEach(actions.methods, id: \.self) { Text($0.label).tag($0) }
        }
        if method.hasMessage {
          TextField("Commit title", text: $title, prompt: Text("Commit title, GitHub's default when empty"))
          TextField("Commit message", text: $message, prompt: Text("Commit message, GitHub's default when empty"), axis: .vertical).lineLimit(3...8)
        }
      }
      if let problem = github.writeErrors["\(repo)#\(number)"] { Text(problem).foregroundStyle(Theme.failing).textSelection(.enabled) }
      HStack {
        if actions.canDisableAutoMerge {
          Button("Turn Off Auto-merge") { run { try await setAutoMerge($0, nodeId: actions.nodeId, on: nil) } }
        } else if actions.canEnableAutoMerge {
          Button("Enable Auto-merge") {
            let request = request
            run { try await setAutoMerge($0, nodeId: actions.nodeId, on: request) }
          }
        }
        if github.writing { ProgressView().controlSize(.small) }
        Spacer()
        Button("Cancel") { dismiss() }.keyboardShortcut(.cancelAction)
        if actions.canMerge {
          Button("Merge Pull Request") {
            let request = request
            run { try await mergePull($0, repo: repo, number: number, request: request) }
          }
        }
      }
      .disabled(github.writing)
    }
    .padding(16).frame(width: 480)
    .onAppear { github.writeErrors["\(repo)#\(number)"] = nil }
  }

  private func run(_ change: @escaping (GitHubClient) async throws -> Void) {
    Task {
      guard await github.write(repo: repo, number: number, change) else { return }
      last = method.rawValue
      dismiss()
    }
  }
}
