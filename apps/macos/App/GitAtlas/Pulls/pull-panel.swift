import GitAtlasKit
import SwiftUI

// Under the pull requests table: the conversation of the selected one as GitHub renders it, or the diff of a file picked in the inspector.
struct PullPanel: View {
  @Environment(AppModel.self) private var app
  @Environment(\.colorScheme) private var scheme
  @Environment(\.look) private var look
  let github: GitHubModel
  let repo: String
  let number: Int
  @AppStorage(StoreKey.diffMode, store: AppDefaults.store) private var standard = DiffMode.inline.rawValue
  @State private var chosen: DiffMode?

  private var key: String { "\(repo)#\(number)" }
  private var mode: DiffMode { chosen ?? DiffMode(rawValue: standard) ?? .inline }

  var body: some View {
    VStack(spacing: 0) {
      PullPanelHeader(github: github, repo: repo, number: number, mode: Binding(get: { mode }, set: { chosen = $0 }))
      Divider()
      content
    }
    .background(Theme.field)
    .onChange(of: app.pages.openPullFile) { chosen = nil }
    .task(id: key) {
      await github.loadConversation(repo: repo, number: number)
      await github.loadActions(repo: repo, number: number)
    }
  }

  @ViewBuilder private var content: some View {
    if let path = app.pages.openPullFile { fileDiff(path) } else { conversation }
  }

  @ViewBuilder private var conversation: some View {
    if let found = github.conversation(repo: repo, number: number) {
      let detail = github.detail(repo: repo, number: number)
      VStack(spacing: 0) {
        ConversationWebView(html: page(found, detail: detail), page: key, actionKey: github.actionKey) { request in
          github.followPageLink(request, repo: repo, number: number, on: app.pages)
        }
        Divider()
        // Its own state for each pull request: nothing typed for one is offered to another.
        PullActionsBar(github: github, repo: repo, number: number).id(key)
      }
      .sheet(item: Binding(get: { request(.edit) }, set: { if $0 == nil { app.pages.commentRequest = nil } })) { EditCommentSheet(github: github, request: $0) }
      .confirmationDialog("Delete this comment?", isPresented: Binding(get: { request(.delete) != nil }, set: { if !$0 { app.pages.commentRequest = nil } }),
                          presenting: request(.delete)) { request in
        Button("Delete Comment", role: .destructive) { github.delete(request) }
      } message: { _ in
        Text("It cannot be undone.")
      }
    } else if let problem = github.conversationErrors[key] {
      PanelMessage(text: problem)
    } else {
      PanelMessage(text: String(localized: "Reading the conversation…"))
    }
  }

  private func request(_ action: PageAction) -> CommentRequest? {
    app.pages.commentRequest.flatMap { $0.action == action && $0.repo == repo && $0.number == number ? $0 : nil }
  }

  private func page(_ found: PullConversation, detail: PullRequestDetail?) -> String {
    var input = PullPageInput(
      conversation: found, checks: detail?.checks ?? [], reviewDecision: detail?.reviewDecision ?? .none, mergeable: detail?.mergeable ?? .unknown,
      dark: scheme == .dark, ago: { parseTimestamp($0).map { Format.ago(Int($0.timeIntervalSince1970)) } ?? "" })
    input.palette = look.palette
    input.actions = github.pullActions[key]
    input.actionKey = github.actionKey
    return pullPageHTML(input)
  }

  @ViewBuilder private func fileDiff(_ path: String) -> some View {
    if let problem = github.patchErrors[key] {
      PanelMessage(text: problem)
    } else if github.pullPatches[key] == nil {
      PanelMessage(text: String(localized: "Reading the diff…"))
    } else if let patch = github.patch(repo: repo, number: number, path: path) {
      let diff = patch.diff
      if diff.hunks.isEmpty { PanelMessage(text: diff.note ?? String(localized: "No differences")) } else { DiffBody(diff: diff, mode: mode) }
    } else {
      PanelMessage(text: String(localized: "GitHub does not list this file in the pull request."))
    }
  }
}

private struct PullPanelHeader: View {
  @Environment(AppModel.self) private var app
  let github: GitHubModel
  let repo: String
  let number: Int
  @Binding var mode: DiffMode

  var body: some View {
    HStack(spacing: 8) {
      Button { app.pages.openPullFile = nil } label: {
        Label("Conversation", systemImage: "text.bubble").foregroundStyle(app.pages.openPullFile == nil ? Theme.strong : Theme.dim)
      }
      .help("What GitHub shows on the pull request page")
      if let path = app.pages.openPullFile, let patch = github.patch(repo: repo, number: number, path: path) {
        Divider().frame(height: 14)
        StatusChip(status: patch.status)
        Text(path.split(separator: "/").last.map(String.init) ?? path).fontWeight(.semibold).foregroundStyle(Theme.strong).lineLimit(1)
        if let old = patch.oldPath { Text("from \(old)").foregroundStyle(Theme.faint).lineLimit(1).truncationMode(.head) }
        LineStats(additions: patch.additions, deletions: patch.deletions)
      } else if let path = app.pages.openPullFile {
        Divider().frame(height: 14)
        Text(path).foregroundStyle(Theme.dim).lineLimit(1).truncationMode(.head)
      }
      Spacer(minLength: 8)
      if app.pages.openPullFile != nil {
        LayoutPicker(mode: $mode)
      }
      Button { Task { await github.loadConversation(repo: repo, number: number, force: true); await github.loadActions(repo: repo, number: number) } } label: { Image(systemName: "arrow.clockwise") }.help("Read the conversation again").accessibilityLabel("Read the conversation again")
      Button { app.pages.pullPanelOpen = false } label: { Image(systemName: "xmark") }.help("Close the panel").accessibilityLabel("Close the panel").keyboardShortcut(.escape, modifiers: [])
    }
    .buttonStyle(.plain).foregroundStyle(Theme.dim)
    .font(.system(size: 12))
    .padding(.horizontal, 12).frame(height: 32)
    .background(Theme.bar)
  }
}
