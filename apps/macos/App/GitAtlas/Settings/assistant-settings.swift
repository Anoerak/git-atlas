import GitAtlasKit
import SwiftUI

// Who writes commit messages and pull request text, and how that tool is found.
struct AssistantSettingsSection: View {
  @AppStorage(StoreKey.assistProvider, store: AppDefaults.store) private var saved = ""
  @AppStorage(StoreKey.assistCommand, store: AppDefaults.store) private var command = ""
  // Named after Copilot, which was the only one.
  @AppStorage(StoreKey.copilotEnabled, store: AppDefaults.store) private var enabled = true
  @AppStorage(StoreKey.copilotConfirm, store: AppDefaults.store) private var confirm = true

  private var provider: AssistProvider { AssistProvider(saved: saved) }

  var body: some View {
    Section("Commit messages and pull request text") {
      Picker("Written by", selection: Binding(get: { provider }, set: { choose($0) })) {
        ForEach(AssistProvider.allCases, id: \.self) { Text($0.label).tag($0) }
      }
      Toggle("Show the Write buttons", isOn: $enabled)
      Toggle("Ask before sending the changes", isOn: $confirm)
      if provider == .custom {
        TextField("Command", text: Binding(get: { command }, set: { if $0 != command { command = $0; confirm = true } }), prompt: Text("program and arguments"))
          .textFieldStyle(.roundedBorder)
      } else {
        ToolFields(provider: provider).id(provider)
      }
      Text(provider.limits).font(.caption).foregroundStyle(.secondary)
      Text("The staged changes and the subjects of the last commits go to it. For a pull request, the commits and changes of the branch, its template and the names of the labels and milestones go. A tool uses its own sign-in: the app keeps no key for it. Lock files, minified files and files that may hold secrets stay out.")
        .font(.caption).foregroundStyle(.secondary)
    }
  }

  // Agreeing to send to one service says nothing about the next, so it is asked again.
  private func choose(_ next: AssistProvider) {
    guard next != provider else { return }
    saved = next.rawValue
    confirm = true
  }
}

private struct ToolFields: View {
  let provider: AssistProvider
  @AppStorage private var model: String
  @AppStorage private var path: String

  init(provider: AssistProvider) {
    self.provider = provider
    _model = AppStorage(wrappedValue: "", StoreKey.assistModel(provider), store: AppDefaults.store)
    _path = AppStorage(wrappedValue: "", StoreKey.assistPath(provider), store: AppDefaults.store)
  }

  var body: some View {
    let name = provider.tool ?? ""
    TextField("Model", text: $model, prompt: Text("The tool's default")).textFieldStyle(.roundedBorder)
    TextField("Path of the \(name) tool", text: $path, prompt: Text("Found automatically")).textFieldStyle(.roundedBorder)
    Text(findTool(name, custom: path).map { "Found at \($0)" } ?? "Not found. Install \(provider.product) and sign in, or set its path.")
      .font(.caption).foregroundStyle(.secondary)
  }
}
