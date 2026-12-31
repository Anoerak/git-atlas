import GitAtlasKit
import SwiftUI

// The sparkle button of the two commit boxes: asks the chosen assistant for a message for what is staged.
struct WriteMessageButton: View {
  let repo: RepoModel
  @AppStorage(StoreKey.copilotEnabled, store: AppDefaults.store) private var enabled = true
  @AppStorage(StoreKey.assistProvider, store: AppDefaults.store) private var writer = ""
  private var provider: AssistProvider { AssistProvider(saved: writer) }

  private var staged: Int { repo.status?.staged.count ?? 0 }
  private var blocked: Bool { repo.writing || repo.running != nil || (staged == 0 && !repo.amend) }

  var body: some View {
    if enabled {
      Button { Task { await repo.writeMessage() } } label: {
        Group {
          if repo.writing { ProgressView().controlSize(.small) } else { Image(systemName: "sparkles") }
        }
        .frame(width: 18, height: 18)
      }
      .buttonStyle(.glass).controlSize(.large).disabled(blocked)
      .help(repo.writing ? "\(provider.subject) is writing the message…" : staged == 0 && !repo.amend ? "Stage some changes first" : "Write the commit message with \(provider.noun)")
    }
  }
}
