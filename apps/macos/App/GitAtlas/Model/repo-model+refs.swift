import AppKit
import GitAtlasKit

// The actions of the graph's menus: branches, tags, stashes, and moving the current branch. Each asks what it needs, runs, and reads the
// repository again; a refusal lands in `actionFailure` as it does for staging.
extension RepoModel {
  // Something to tell the person that is not a git failure.
  func say(_ message: String) { actionFailure = ActionFailure(message: message, output: nil) }

  func checkout(_ ref: String, kind: CheckoutKind) async {
    await perform(String(localized: "Checking out")) { try await GitAtlasKit.checkout(git, ref: ref, kind: kind) }
  }

  func createBranch(from: String) async {
    let git = self.git
    guard let name = await Prompts.askText(String(localized: "Name of the new branch (it will be checked out)"), validate: { await branchNameError(git, $0) }) else { return }
    await perform(String(localized: "Creating the branch")) { try await GitAtlasKit.createBranch(git, name: name, from: from) }
  }

  func renameBranch(_ current: String) async {
    let git = self.git
    guard let name = await Prompts.askText(String(localized: "Rename \(current) to"), value: current, validate: { await branchNameError(git, $0) }),
      name.trimmingCharacters(in: .whitespaces) != current else { return }
    await perform(String(localized: "Renaming")) { try await GitAtlasKit.renameBranch(git, from: current, to: name) }
  }

  func deleteBranch(_ name: String) async {
    guard Prompts.confirm(Confirm.deleteBranch(name)) else { return }
    var outcome = BranchDeletion.deleted
    await perform(String(localized: "Deleting the branch")) { outcome = try await GitAtlasKit.deleteBranch(git, name: name) }
    guard outcome == .notFullyMerged, Prompts.confirm(Confirm.deleteUnmergedBranch(name)) else { return }
    await perform(String(localized: "Deleting the branch")) { _ = try await GitAtlasKit.deleteBranch(git, name: name, force: true) }
  }

  func deleteRemoteBranch(remote: String, name: String) async {
    let branch = name.hasPrefix("\(remote)/") ? String(name.dropFirst(remote.count + 1)) : name
    guard Prompts.confirm(Confirm.deleteRemoteBranch(remote: remote, branch: branch)) else { return }
    await perform(String(localized: "Deleting on \(remote)")) { try await GitAtlasKit.deleteRemoteBranch(git, remote: remote, name: name) }
  }

  func createTag(at: String) async {
    let git = self.git
    guard let name = await Prompts.askText(String(localized: "Name of the new tag"), validate: { await tagNameError(git, $0) }),
      let kind = Prompts.choose(String(localized: "Kind of tag"), options: [String(localized: "Lightweight: just a name pointing at the commit"), String(localized: "Annotated: keeps a message, author and date")]) else { return }
    var message: String?
    if kind == 1 {
      guard let text = await Prompts.askText(String(localized: "Message for tag \(name.trimmingCharacters(in: .whitespaces))"), validate: { $0.trimmingCharacters(in: .whitespaces).isEmpty ? String(localized: "Enter a message.") : nil }) else { return }
      message = text
    }
    await perform(String(localized: "Creating the tag")) { try await GitAtlasKit.createTag(git, name: name, at: at, message: message) }
  }

  func deleteTag(_ name: String) async {
    guard Prompts.confirm(Confirm.deleteTag(name)) else { return }
    await perform(String(localized: "Deleting the tag")) { try await GitAtlasKit.deleteTag(git, name: name) }
  }

  func pushTag(_ name: String) async {
    let remotes = await listRemotes(git)
    guard !remotes.isEmpty else { return say(String(localized: "This repository has no remote.")) }
    var remote = remotes[0]
    if remotes.count > 1 {
      guard let index = Prompts.choose(String(localized: "Push tag \(name) to which remote?"), options: remotes, action: String(localized: "Push")) else { return }
      remote = remotes[index]
    }
    await perform(String(localized: "Pushing the tag")) { try await GitAtlasKit.pushTag(git, remote: remote, name: name) }
  }

  func merge(_ ref: String) async { await openMerge(ref) }

  func rebase(onto: String) async {
    guard let branch = await currentBranch(git) else { return say(String(localized: "Check out a branch before rebasing.")) }
    guard Prompts.confirm(Confirm.rebase(branch: branch, onto: onto)) else { return }
    await perform(String(localized: "Rebasing")) { try await GitAtlasKit.rebase(git, onto: onto) }
  }

  func cherryPick(_ hash: String, isMerge: Bool) async {
    guard Prompts.confirm(Confirm.cherryPick(hash, isMerge: isMerge)) else { return }
    await perform(String(localized: "Cherry-picking")) { try await GitAtlasKit.cherryPick(git, hash: hash, isMerge: isMerge) }
  }

  func revert(_ hash: String, isMerge: Bool) async {
    guard Prompts.confirm(Confirm.revert(hash, isMerge: isMerge)) else { return }
    await perform(String(localized: "Reverting")) { try await GitAtlasKit.revert(git, hash: hash, isMerge: isMerge) }
  }

  func reset(to hash: String, mode: ResetMode) async {
    guard let branch = await currentBranch(git) else { return say(String(localized: "Check out a branch before resetting.")) }
    if mode == .hard, !Prompts.confirm(Confirm.hardReset(branch: branch, hash: hash)) { return }
    await perform(String(localized: "Resetting")) { try await GitAtlasKit.reset(git, hash: hash, mode: mode) }
  }

  func applyStash(_ ref: String) async { await perform(String(localized: "Applying the stash")) { try await GitAtlasKit.applyStash(git, ref: ref) } }
  func popStash(_ ref: String) async { await perform(String(localized: "Applying the stash")) { try await GitAtlasKit.popStash(git, ref: ref) } }

  func dropStash(_ ref: String) async {
    guard Prompts.confirm(Confirm.dropStash(ref)) else { return }
    await perform(String(localized: "Dropping the stash")) { try await GitAtlasKit.dropStash(git, ref: ref) }
  }

  // Undoes the newest move of HEAD after saying what it does.
  func undo() async {
    do { try await guardNoOperation(git) } catch let error as ActionRefused { return say(error.message) } catch { return say("\(error)") }
    let data = await readReflog(git)
    guard let plan = data.undo else { return say(data.undoReason ?? String(localized: "There is nothing to undo.")) }
    guard Prompts.confirm(Confirm.undo(plan)) else { return }
    var note: String?
    await perform(String(localized: "Undoing")) { note = try await applyUndo(git, plan: plan) }
    if let note { say(note) }
  }

  func copy(_ text: String) {
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
  }

  func copyMessage(of hash: String) async {
    guard let text = try? await commitMessage(git, hash: hash) else { return }
    copy(text)
  }

  func openOnRemote(_ hash: String) async {
    do { NSWorkspace.shared.open(try await remoteCommitPage(git, hash: hash)) } catch let error as ActionRefused { say(error.message) } catch { say("\(error)") }
  }
}
