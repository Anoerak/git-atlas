import AppKit
import GitAtlasKit
import SwiftUI

// The form of a new pull request, and afterwards what was opened.
struct OpenPullDialogView: View {
  @Environment(AppModel.self) private var app
  let repo: RepoModel
  @AppStorage(StoreKey.copilotEnabled, store: AppDefaults.store) private var writerShown = true
  @AppStorage(StoreKey.assistProvider, store: AppDefaults.store) private var writer = ""

  var body: some View {
    if let dialog = repo.openPullDialog {
      if let made = dialog.made { done(made, note: dialog.note) } else { form(dialog) }
    }
  }

  private func done(_ made: CreatedPull, note: String?) -> some View {
    DialogFrame(title: "Opened #\(made.number)", subtitle: made.url) {
      Text(note ?? "").font(Theme.small).foregroundStyle(Theme.failing)
        .frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 20).padding(.bottom, 12)
    } buttons: {
      Button("Open on GitHub") {
        if let url = URL(string: made.url), url.scheme == "https" { NSWorkspace.shared.open(url) }
        repo.closeOpenPull()
      }
      Button("Done") { repo.closeOpenPull() }.keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
    }
    .frame(width: 520)
  }

  private func form(_ dialog: OpenPullDialog) -> some View {
    DialogFrame(title: "Open a pull request", subtitle: "\(dialog.facts.head) on \(dialog.facts.remote), a branch of \(dialog.facts.repo)",
                note: dialog.failure ?? unpushedNote(dialog.facts.unpushed), noteIsError: dialog.failure != nil) {
      ScrollView {
        VStack(alignment: .leading, spacing: 10) {
          HStack(spacing: 8) {
            TextField("Title", text: field(\.title, "")).textFieldStyle(.roundedBorder)
            if writerShown {
              Button { repo.writePullText() } label: {
                if dialog.writing { ProgressView().controlSize(.small) } else { Label("Write", systemImage: "sparkles") }
              }
              .disabled(dialog.writing || dialog.busy)
              .help("Write the title, the description and the labels with \(AssistProvider(saved: writer).noun). Replaces what is here.")
            }
          }
          Text("Description (markdown)").font(Theme.small).foregroundStyle(Theme.secondary)
          TextEditor(text: field(\.body, "")).font(.system(size: 12, design: .monospaced)).frame(height: 190)
            .scrollContentBackground(.hidden).padding(6).background(.quinary, in: RoundedRectangle(cornerRadius: 6))
          HStack(spacing: 14) {
            Picker("Into", selection: field(\.base, "")) { ForEach(dialog.bases, id: \.self) { Text($0).tag($0) } }.fixedSize()
            Toggle("Create as a draft", isOn: field(\.draft, false))
          }
          if dialog.choices.canTriage { extras(dialog) }
        }
        .padding(.horizontal, 20).padding(.bottom, 12)
      }
    } buttons: {
      Button("Cancel") { repo.closeOpenPull() }.keyboardShortcut(.cancelAction).disabled(dialog.busy)
      Button("Create") { Task { await repo.createPullRequest(github: app.github) } }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent)
        .disabled(dialog.busy || dialog.writing || dialog.title.trimmingCharacters(in: .whitespaces).isEmpty)
    }
    .frame(width: 640, height: 600)
    .interactiveDismissDisabled(dialog.busy)
  }

  private func unpushedNote(_ count: Int) -> String {
    count == 0 ? "" : "\(count) \(count == 1 ? "commit is" : "commits are") not pushed yet: the pull request will not have \(count == 1 ? "it" : "them") until you push."
  }

  @ViewBuilder private func extras(_ dialog: OpenPullDialog) -> some View {
    if !dialog.choices.labels.isEmpty {
      Text("Labels").font(Theme.small).foregroundStyle(Theme.secondary)
      FlowLayout(spacing: 4) {
        ForEach(dialog.choices.labels, id: \.name) { label in
          Toggle(isOn: Binding(
            get: { dialog.labels.contains(label.name) },
            set: { on in
              if on { repo.openPullDialog?.labels.insert(label.name) } else { repo.openPullDialog?.labels.remove(label.name) }
            })) {
              // The mark, not only the colour, which a window in the background does not show.
              HStack(spacing: 3) {
                if dialog.labels.contains(label.name) { Image(systemName: "checkmark") }
                Text(label.name)
              }
            }
            .toggleStyle(.button).controlSize(.small).help(label.description)
        }
      }
    }
    if !dialog.choices.milestones.isEmpty {
      Picker("Milestone", selection: field(\.milestone, nil)) {
        Text("No milestone").tag(Int?.none)
        ForEach(dialog.choices.milestones, id: \.number) { Text($0.title).tag(Int?.some($0.number)) }
      }
      .fixedSize()
    }
    TextField("Assignees: user names, separated by commas", text: field(\.assignees, "")).textFieldStyle(.roundedBorder)
  }

  private func field<Value>(_ path: WritableKeyPath<OpenPullDialog, Value>, _ empty: Value) -> Binding<Value> {
    Binding(get: { repo.openPullDialog?[keyPath: path] ?? empty }, set: { repo.openPullDialog?[keyPath: path] = $0 })
  }
}
