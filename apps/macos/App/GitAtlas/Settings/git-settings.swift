import GitAtlasKit
import SwiftUI

struct GitPane: View {
  @AppStorage(StoreKey.flatBranches, store: AppDefaults.store) private var flatBranches = false
  @AppStorage(StoreKey.hoverCards, store: AppDefaults.store) private var hoverCards = true
  @AppStorage(StoreKey.hoverDelay, store: AppDefaults.store) private var hoverDelay = 500
  @AppStorage(StoreKey.allowForcePush, store: AppDefaults.store) private var allowForcePush = false
  @AppStorage(StoreKey.copilotEnabled, store: AppDefaults.store) private var copilotEnabled = true
  @AppStorage(StoreKey.copilotConfirm, store: AppDefaults.store) private var copilotConfirm = true
  @AppStorage(StoreKey.copilotModel, store: AppDefaults.store) private var copilotModel = ""
  @AppStorage(StoreKey.copilotPath, store: AppDefaults.store) private var copilotPath = ""
  @AppStorage(StoreKey.commitsPerPage, store: AppDefaults.store) private var commitsPerPage = 500
  @Environment(AppModel.self) private var app

  var body: some View {
    Form {
      DiffSettingsSection()
      Section("Side panel") {
        Toggle("Flat branch list", isOn: $flatBranches)
        Text("One list with the whole name of each branch, remote branch and tag, instead of folders at each slash.").font(.caption).foregroundStyle(.secondary)
      }
      Section("Hover cards") {
        Toggle("Show details of a commit when the pointer rests on it", isOn: $hoverCards)
        Stepper("Card delay: \(hoverDelay) ms", value: $hoverDelay, in: 100...2000, step: 100).disabled(!hoverCards)
      }
      Section("Graph") {
        Stepper("Commits per page: \(commitsPerPage)", value: $commitsPerPage, in: 50...5000, step: 50)
        Text("The first read of the history, and each press of \"Show more commits\".").font(.caption).foregroundStyle(.secondary)
      }
      Section("Commit messages with Copilot") {
        Toggle("Show the Write buttons", isOn: $copilotEnabled)
        Toggle("Ask before sending the changes", isOn: $copilotConfirm)
        TextField("Model", text: $copilotModel, prompt: Text("Copilot's default")).textFieldStyle(.roundedBorder)
        TextField("Path of the copilot tool", text: $copilotPath, prompt: Text("Found automatically")).textFieldStyle(.roundedBorder)
        Text(findCopilot(custom: copilotPath).map { "Found at \($0)" } ?? "Not found. Install it with brew install --cask copilot-cli and run copilot login in a terminal.")
          .font(.caption).foregroundStyle(.secondary)
        Text("The staged changes and the subjects of the last commits go to GitHub Copilot through its command line tool, which uses its own sign-in. For a pull request, the commits and changes of the branch, its template and the names of the labels and milestones go. Lock files and files that may hold secrets stay out.")
          .font(.caption).foregroundStyle(.secondary)
      }
      Section("Pull and push") {
        Toggle("Allow force push (with lease)", isOn: $allowForcePush)
        Text("After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch.").font(.caption).foregroundStyle(.secondary)
      }
    }
    .formStyle(.grouped)
    .onChange(of: commitsPerPage) { for repo in app.repos { Task { await repo.repage() } } }
  }
}
