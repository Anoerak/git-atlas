import AppKit
import GitAtlasKit
import UniformTypeIdentifiers

struct NotesDialog {
  var from: String
  var to: String
  var data: NotesData?
  var error: String?
  var options = NotesOptions()
  var preview = false

  var result: NotesResult? { data.map { buildReleaseNotes($0, options) } }
}

// Release notes for the commits one ref has and another does not, as Markdown to copy into a changelog or a GitHub release.
extension RepoModel {
  func openNotes(from: String) async {
    notesDialog = NotesDialog(from: from, to: headName ?? "HEAD")
    await loadNotes()
  }

  func closeNotes() {
    notesSequence += 1
    notesDialog = nil
  }

  func chooseNotesRef(from: String? = nil, to: String? = nil) async {
    if let from { notesDialog?.from = from }
    if let to { notesDialog?.to = to }
    await loadNotes()
  }

  private func loadNotes() async {
    guard let dialog = notesDialog else { return }
    notesSequence += 1
    let sequence = notesSequence
    notesDialog?.data = nil
    notesDialog?.error = nil
    do {
      let data = try await readNotes(git, from: dialog.from, to: dialog.to)
      if sequence == notesSequence { notesDialog?.data = data }
    } catch {
      if sequence == notesSequence { notesDialog?.error = RepoModel.describe(error) }
    }
  }

  func copyNotes() {
    guard let markdown = notesDialog?.result?.markdown else { return }
    copy(markdown)
  }

  func saveNotes() {
    guard let dialog = notesDialog, let markdown = dialog.result?.markdown else { return }
    let panel = NSSavePanel()
    panel.nameFieldStringValue = "release-notes-\(dialog.to.replacingOccurrences(of: "/", with: "-")).md"
    panel.allowedContentTypes = [UTType(filenameExtension: "md") ?? .plainText]
    guard panel.runModal() == .OK, let url = panel.url else { return }
    do {
      try markdown.write(to: url, atomically: true, encoding: .utf8)
    } catch {
      say(String(localized: "The notes could not be saved: \(error.localizedDescription)"))
    }
  }
}
