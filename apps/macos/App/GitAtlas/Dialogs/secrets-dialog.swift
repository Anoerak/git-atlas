import GitAtlasKit
import SwiftUI

// Secrets that any commit of any branch or tag holds: what and where, never the value.
struct SecretsDialogView: View {
  let repo: RepoModel
  @Environment(AppModel.self) private var app

  private var dialog: SecretsDialog { repo.secretsDialog ?? SecretsDialog() }
  private var hidden: Int { (dialog.found?.count ?? 0) - dialog.shown.count }

  var body: some View {
    DialogFrame(title: String(localized: "Secrets in the History"),
                subtitle: String(localized: "Every commit of every branch and tag is read on this Mac. Nothing is sent anywhere, and no value is shown or kept."),
                note: dialog.failure ?? (dialog.shown.isEmpty ? "" : String(localized: "If one was ever pushed, treat it as leaked: revoke it first.")),
                noteIsError: dialog.failure != nil) {
      content
    } buttons: {
      if hidden > 0 { Button("Show Dismissed (\(hidden))") { repo.showDismissedSecrets() } }
      Button(dialog.found == nil ? "Cancel" : "Close") { repo.closeSecretSearch() }.keyboardShortcut(.cancelAction)
    }
    .frame(width: 660, height: 520)
  }

  @ViewBuilder
  private var content: some View {
    if dialog.found == nil {
      VStack(spacing: 8) {
        ProgressView(value: Double(dialog.read), total: Double(max(dialog.total, dialog.read, 1))).frame(width: 260)
        Text("\(dialog.read) of \(dialog.total) commits read").font(Theme.small).foregroundStyle(Theme.muted)
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)
    } else if dialog.shown.isEmpty {
      Text(dialog.failure == nil ? "No secrets were found." : "The history could not be read.")
        .font(Theme.base).foregroundStyle(Theme.muted).frame(maxWidth: .infinity, maxHeight: .infinity)
    } else {
      ScrollView {
        LazyVStack(spacing: 0) {
          ForEach(dialog.shown) { finding in
            row(finding)
            Divider().padding(.leading, 20)
          }
        }
      }
    }
  }

  private func row(_ finding: SecretFinding) -> some View {
    HStack(spacing: 10) {
      VStack(alignment: .leading, spacing: 2) {
        Text(finding.line.map { "\(finding.path):\($0)" } ?? finding.path).font(Theme.base).lineLimit(1).truncationMode(.middle).textSelection(.enabled)
        Text([finding.kind.title, finding.commit.map(shortHash), finding.subject].compactMap { $0 }.joined(separator: " · "))
          .font(Theme.small).foregroundStyle(Theme.muted).lineLimit(1)
      }
      Spacer(minLength: 8)
      if let commit = finding.commit {
        Button("Show") {
          repo.closeSecretSearch()
          app.section = .graph
          Task { await repo.reveal(commit) }
        }
        .help("Show this commit in the graph")
      }
      Button("Not a Secret") { repo.dismissSecret(finding) }
      Button("Remove…") {
        repo.closeSecretSearch()
        repo.openRemoval(path: finding.path)
      }
      .help("Remove this file from the whole history")
    }
    .controlSize(.small)
    .padding(.horizontal, 20).padding(.vertical, 7)
  }
}
