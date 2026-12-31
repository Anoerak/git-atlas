import AppKit
import GitAtlasKit
import SwiftUI

struct OperationCardBody: View {
  let activity: Activity
  let op: OperationBody
  let repo: RepoModel?
  let controller: NotchController
  @Environment(AppModel.self) private var app

  // A whole phrase for each operation: the word does not slot into every language.
  private var words: (resume: String, abort: String, ask: String, hint: String) {
    switch op.kind {
    case .merge: (String(localized: "Continue the merge"), String(localized: "Abort merge"), String(localized: "Abort the merge?"), String(localized: "Abort the merge. Asks first."))
    case .rebase: (String(localized: "Continue the rebase"), String(localized: "Abort rebase"), String(localized: "Abort the rebase?"), String(localized: "Abort the rebase. Asks first."))
    case .cherryPick: (String(localized: "Continue the cherry-pick"), String(localized: "Abort cherry-pick"), String(localized: "Abort the cherry-pick?"), String(localized: "Abort the cherry-pick. Asks first."))
    case .revert: (String(localized: "Continue the revert"), String(localized: "Abort revert"), String(localized: "Abort the revert?"), String(localized: "Abort the revert. Asks first."))
    }
  }
  private var busy: Bool { repo?.running != nil }

  var body: some View {
    VStack(alignment: .leading, spacing: 10) {
      where_
      if let total = op.total, total > 1 { segments(total) }
      if !op.files.isEmpty { files }
      buttons
      if let failure = repo?.actionFailure { Text(failure.message).foregroundStyle(Theme.failing).lineLimit(2) }
    }
  }

  private var where_: some View {
    HStack(spacing: 6) {
      if let branch = op.branch {
        Text(branch).fontWeight(.bold)
        if let onto = op.onto {
          Text("onto").foregroundStyle(Theme.secondary)
          Text(onto).fontWeight(.bold)
        }
      }
      if let hash = op.stoppedHash {
        Text("· stopped at").foregroundStyle(Theme.secondary)
        Text(String(hash.prefix(7))).font(Theme.mono)
        Text(op.stoppedSubject ?? "").foregroundStyle(Theme.secondary).lineLimit(1)
      }
    }
  }

  private func segments(_ total: Int) -> some View {
    HStack(spacing: 4) {
      ForEach(0..<total, id: \.self) { index in
        let step = (op.step ?? 1) - 1
        RoundedRectangle(cornerRadius: 2)
          .fill(index < step ? Theme.passing : index == step ? (op.files.isEmpty ? Theme.running : Theme.failing) : Theme.chip)
          .frame(height: 4)
      }
    }
  }

  private var files: some View {
    VStack(spacing: 0) {
      ForEach(Array(op.files.prefix(5)), id: \.self) { path in
        HStack(spacing: 8) {
          Text("U").font(.system(size: 10, weight: .bold)).foregroundStyle(Theme.failing)
            .frame(width: 16, height: 16).background(Theme.failing.opacity(0.18), in: .rect(cornerRadius: 4))
          Text((path as NSString).lastPathComponent).fontWeight(.semibold)
          Text((path as NSString).deletingLastPathComponent).foregroundStyle(Theme.faint).lineLimit(1)
          Spacer()
          Text("in conflict").foregroundStyle(Theme.secondary)
        }
        .frame(height: 26)
        .help(path)
      }
      if op.files.count > 5 { Text("and \(op.files.count - 5) more").foregroundStyle(Theme.faint).frame(maxWidth: .infinity, alignment: .leading).padding(.top, 2) }
    }
  }

  private var buttons: some View {
    HStack(spacing: 8) {
      Button { app.open(.editor(repoPath: activity.repoPath ?? "")) } label: { Label("Open in VS Code", systemImage: "arrow.up.forward.app") }
        .buttonStyle(.glassProminent).help("Open the repository in VS Code to resolve the files")
      Button { app.open(.graph(repoPath: activity.repoPath ?? "")); controller.close() } label: { Label("Show in graph", systemImage: "point.3.connected.trianglepath.dotted") }
        .buttonStyle(.glass)
      Spacer()
      Button("Continue") { Task { await repo?.continueOperation() } }
        .buttonStyle(.glass).disabled(!op.files.isEmpty || busy)
        .help(op.files.isEmpty ? words.resume : String(localized: "Resolve the files in conflict first"))
      Button(words.abort) { if confirmAbort() { Task { await repo?.abortOperation() } } }
        .buttonStyle(.glass).foregroundStyle(Theme.failing).disabled(busy)
        .help(words.hint)
    }
    .disabled(activity.repoPath == nil)
  }

  private func confirmAbort() -> Bool {
    let alert = NSAlert()
    alert.alertStyle = .warning
    alert.messageText = words.ask
    alert.informativeText = abortWarning(kind: op.kind)
    alert.addButton(withTitle: words.abort)
    alert.addButton(withTitle: String(localized: "Cancel"))
    NSApp.activate()
    return alert.runModal() == .alertFirstButtonReturn
  }
}
