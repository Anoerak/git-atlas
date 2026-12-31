import GitAtlasKit
import SwiftUI

// The commits one ref has and another does not, written as Markdown for a changelog or a GitHub release.
struct NotesDialogView: View {
  let repo: RepoModel

  private var dialog: NotesDialog? { repo.notesDialog }

  var body: some View {
    DialogFrame(
      title: String(localized: "Release notes"), subtitle: String(localized: "Copy the result into your changelog or a GitHub release."),
      note: String(localized: "Titles come from the pull request merge commits, so a branch name is used when the merge has no title.")
    ) {
      if let dialog {
        VStack(alignment: .leading, spacing: 10) {
          refs(dialog)
          options(dialog)
          summary(dialog)
          Picker("View", selection: Binding(get: { repo.notesDialog?.preview ?? false }, set: { repo.notesDialog?.preview = $0 })) {
            Text("Markdown").tag(false)
            Text("Preview").tag(true)
          }
          .pickerStyle(.segmented).labelsHidden().frame(width: 220)
          NotesBody(result: dialog.result, preview: dialog.preview)
        }
        .padding(.horizontal, 20).padding(.bottom, 12)
      }
    } buttons: {
      Button("Close") { repo.closeNotes() }.keyboardShortcut(.cancelAction)
      Button("Save…") { repo.saveNotes() }.disabled(dialog?.result == nil)
      Button { repo.copyNotes() } label: { Label("Copy Markdown", systemImage: "doc.on.doc") }
        .keyboardShortcut(.defaultAction).buttonStyle(.borderedProminent).disabled(dialog?.result == nil)
    }
    .frame(width: 720, height: 620)
  }

  private func refs(_ dialog: NotesDialog) -> some View {
    HStack(spacing: 10) {
      RefPicker(title: String(localized: "From (older)"), value: dialog.from, refs: repo.refs) { name in Task { await repo.chooseNotesRef(from: name) } }
      Image(systemName: "arrow.right").foregroundStyle(Theme.muted)
      RefPicker(title: String(localized: "To"), value: dialog.to, refs: repo.refs) { name in Task { await repo.chooseNotesRef(to: name) } }
      Spacer(minLength: 0)
    }
  }

  private func options(_ dialog: NotesDialog) -> some View {
    HStack(spacing: 16) {
      Picker("Group by", selection: Binding(get: { repo.notesDialog?.options.group ?? .pullRequest }, set: { repo.notesDialog?.options.group = $0 })) {
        Text("Pull request").tag(NotesGroup.pullRequest)
        Text("Author").tag(NotesGroup.author)
        Text("None").tag(NotesGroup.none)
      }
      .pickerStyle(.segmented).frame(width: 320)
      Toggle("Hash", isOn: Binding(get: { repo.notesDialog?.options.hash ?? true }, set: { repo.notesDialog?.options.hash = $0 }))
      // Grouped by author, the name is already the heading of each list.
      Toggle("Author", isOn: Binding(get: { repo.notesDialog?.options.author ?? true }, set: { repo.notesDialog?.options.author = $0 })).disabled(dialog.options.group == .author)
      Toggle("Message body", isOn: Binding(get: { repo.notesDialog?.options.body ?? false }, set: { repo.notesDialog?.options.body = $0 }))
      Spacer(minLength: 0)
    }
    .toggleStyle(.checkbox).font(Theme.small)
  }

  private func summary(_ dialog: NotesDialog) -> some View {
    HStack(alignment: .top) {
      if let result = dialog.result, let data = dialog.data {
        Text(describeNotes(result.summary, dialog.options.group, truncated: data.truncated).joined(separator: "\n")).font(Theme.small).foregroundStyle(Theme.secondary)
        Spacer(minLength: 8)
        Text("\(result.lines) lines").font(Theme.small).foregroundStyle(Theme.muted)
      } else {
        Text(dialog.error ?? String(localized: "Reading the commits…")).font(Theme.small).foregroundStyle(dialog.error == nil ? Theme.secondary : Theme.failing)
      }
    }
    .frame(minHeight: 32, alignment: .topLeading)
  }
}

private struct NotesBody: View {
  let result: NotesResult?
  let preview: Bool

  var body: some View {
    ScrollView {
      if let result {
        if preview { rendered(result.markdown) } else {
          Text(result.markdown.trimmingCharacters(in: .newlines)).font(Theme.mono).textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading).padding(12)
        }
      }
    }
    .background(Theme.field, in: RoundedRectangle(cornerRadius: 6))
    .frame(maxHeight: .infinity)
  }

  private func rendered(_ markdown: String) -> some View {
    VStack(alignment: .leading, spacing: 6) {
      ForEach(Array(parseNotes(markdown).enumerated()), id: \.offset) { _, block in
        switch block {
        case .title(let text): Text(text).font(.system(size: 17, weight: .semibold)).padding(.bottom, 2)
        case .heading(let text): Text(text).font(.system(size: 14, weight: .semibold)).padding(.top, 8)
        case .item(let text, let body):
          VStack(alignment: .leading, spacing: 1) {
            HStack(alignment: .firstTextBaseline, spacing: 6) { Text("•"); spans(text) }
            ForEach(Array(body.enumerated()), id: \.offset) { _, row in Text(row).font(Theme.small).foregroundStyle(Theme.secondary).padding(.leading, 14) }
          }
        }
      }
    }
    .textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading).padding(14)
  }

  private func spans(_ text: String) -> Text {
    codeSpans(text).reduce(Text("")) { $0 + ($1.code ? Text($1.text).font(Theme.mono) : Text($1.text)) }
  }
}
