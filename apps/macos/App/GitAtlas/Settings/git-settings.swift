import GitAtlasKit
import SwiftUI

struct GitPane: View {
  @AppStorage(StoreKey.flatBranches, store: AppDefaults.store) private var flatBranches = false
  @AppStorage(StoreKey.hoverCards, store: AppDefaults.store) private var hoverCards = true
  @AppStorage(StoreKey.hoverDelay, store: AppDefaults.store) private var hoverDelay = 500
  @AppStorage(StoreKey.allowForcePush, store: AppDefaults.store) private var allowForcePush = false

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
      AssistantSettingsSection()
      Section("Pull and push") {
        Toggle("Allow force push (with lease)", isOn: $allowForcePush)
        Text("After a rebase or a reset, publishing the branch needs a force push. It refuses if somebody else pushed since your last fetch.").font(.caption).foregroundStyle(.secondary)
      }
    }
    .formStyle(.grouped)
  }
}
