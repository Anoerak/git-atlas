import GitAtlasKit
import SwiftUI

// What looks like a secret among the files about to be committed, one row a file, with what can be done about it.
struct SecretWarning: View {
  let repo: RepoModel
  private let limit = 3

  var body: some View {
    let files = secretsByFile(repo.stagedSecrets)
    VStack(alignment: .leading, spacing: 6) {
      Label("Possible secrets in what you are about to commit", systemImage: "exclamationmark.triangle.fill")
        .font(.system(size: 12, weight: .semibold)).foregroundStyle(Theme.running)
      ForEach(files.prefix(limit)) { row($0) }
      if files.count > limit { Text("and \(files.count - limit) more").font(Theme.small).foregroundStyle(Theme.muted) }
    }
    .accessibilityElement(children: .contain)
  }

  private func row(_ file: SecretFile) -> some View {
    // Nil for what only an amend brings back: the last commit's own changes are not staged.
    let staged = repo.status?.staged.first { $0.path == file.path }
    let reasons = file.findings.map { finding in finding.line.map { String(localized: "\(finding.kind.title), line \($0)") } ?? finding.kind.title }
    return HStack(spacing: 8) {
      VStack(alignment: .leading, spacing: 1) {
        Text(file.path).font(Theme.base).lineLimit(1).truncationMode(.middle)
        Text(reasons.joined(separator: " · ")).font(Theme.small).foregroundStyle(Theme.muted).lineLimit(1).help(reasons.joined(separator: "\n"))
      }
      Spacer(minLength: 8)
      if let staged {
        Button("Unstage") { Task { await repo.unstage([staged.oldPath, staged.path].compactMap { $0 }) } }
        if staged.status == .A {
          Button("Ignore") { Task { await repo.ignoreSecretFile(staged.path) } }.help("Unstage it and add it to .gitignore")
        }
      }
      Button("Not a Secret") { file.findings.forEach(repo.dismissSecret) }
    }
    .controlSize(.small)
  }
}
