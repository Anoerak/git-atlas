import GitAtlasKit
import SwiftUI

struct GitPane: View {
  @AppStorage(StoreKey.flatBranches, store: AppDefaults.store) private var flatBranches = false
  @AppStorage(StoreKey.hoverCards, store: AppDefaults.store) private var hoverCards = true
  @AppStorage(StoreKey.hoverDelay, store: AppDefaults.store) private var hoverDelay = 500
  @AppStorage(StoreKey.allowForcePush, store: AppDefaults.store) private var allowForcePush = false
  @AppStorage(StoreKey.commitsPerPage, store: AppDefaults.store) private var commitsPerPage = 500
  @Environment(AppModel.self) private var app

  var body: some View {
    Form {
      SettingsHeader(pane: .git)
      Section {
        Stepper("Commits per page: \(commitsPerPage)", value: $commitsPerPage, in: 50...5000, step: 50)
      } header: {
        Text("Graph")
      } footer: {
        Text("The first read of the history, and each press of \"Show more commits\".")
      }
      Section("Hover cards") {
        Toggle("Show details of a commit when the pointer rests on it", isOn: $hoverCards)
        Stepper("Card delay: \(hoverDelay) ms", value: $hoverDelay, in: 100...2000, step: 100).disabled(!hoverCards)
      }
      Section {
        Toggle("Flat branch list", isOn: $flatBranches)
      } header: {
        Text("Side panel")
      } footer: {
        Text("One list with the whole name of each branch, remote branch and tag, instead of folders at each slash.")
      }
      Section {
        Toggle("Allow force push (with lease)", isOn: $allowForcePush)
      } header: {
        Text("Pull and push")
      } footer: {
        Text("After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch.")
      }
      DiffSettingsSection()
      AssistantSettingsSection()
    }
    .formStyle(.grouped)
    .onChange(of: commitsPerPage) { for repo in app.hub.repos { Task { await repo.repage() } } }
  }
}
