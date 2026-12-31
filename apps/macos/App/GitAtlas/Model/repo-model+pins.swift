import Foundation
import GitAtlasKit

// Commits set aside to come back to. They live in the app's settings, per repository, and never in git.
extension RepoModel {
  func isPinned(_ hash: String) -> Bool { pins.contains { $0.hash == hash } }

  func loadPins() { pins = AppDefaults.pins(for: path) }

  // Pins after asking for a note, or unpins. Dismissing the box leaves everything as it was.
  func setPinned(_ hash: String, subject: String, pinned: Bool) async {
    guard hash != wipHash else { return }
    if !pinned { return save(hash, subject: subject, note: nil) }
    guard let note = await Prompts.askText(String(localized: "Note for this pin (optional)"), placeholder: String(localized: "Why did you pin it?"), action: String(localized: "Pin")) else { return }
    save(hash, subject: subject, note: note)
  }

  func editPinNote(_ hash: String) async {
    guard let pin = pins.first(where: { $0.hash == hash }),
      let note = await Prompts.askText(String(localized: "Note for this pin (optional)"), value: pin.note, placeholder: String(localized: "Why did you pin it?"), action: String(localized: "Save"))
    else { return }
    save(hash, subject: pin.subject, note: note)
  }

  private func save(_ hash: String, subject: String, note: String?) {
    pins = settingPin(pins, hash: hash, subject: subject, note: note, now: Date().timeIntervalSince1970 * 1000)
    AppDefaults.setPins(pins, for: path)
  }

  // The eye on a branch in the side panel.
  func toggleVisibility(_ name: String) async {
    let all = (refs?.branches ?? []).map(\.name) + (refs?.remotes ?? []).map(\.name)
    await setFilter(GraphFilter(branches: togglingBranch(filter.branches, name, among: all), remotes: filter.remotes, tags: filter.tags, stashes: filter.stashes, firstParent: filter.firstParent))
  }
}
