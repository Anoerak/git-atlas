import Foundation
import GitAtlasKit

// Debug builds only. GITATLAS_ACT=<action>:<argument>[:<argument>] runs one of the graph menus' actions on the open repository, so it can be
// checked without a right click. A revision such as HEAD~1 stands for its hash. With GITATLAS_AUTOCONFIRM=1 the questions answer themselves,
// and GITATLAS_ANSWER is the text a name prompt gets. Actions: checkout:<ref>:<branch|remote|tag|commit>, createBranch:<from>, createTag:<at>,
// renameBranch:<name>, deleteBranch:<name>, deleteTag:<name>, merge:<ref>, rebase:<onto>, cherryPick:<rev>, revert:<rev>, reset:<rev>:<soft|mixed|hard>,
// releaseNotes:<from>[:author,body,preview], where:<rev>, focus:<branch>, selectCompare:<rev>, dragBranch:<branch> (with GITATLAS_DROP=<hash prefix> the hint shows on that row), move:<branch>:<rev>, pick:<rev>:<branch>, writeMessage, interactiveRebase:<onto>[:autosquash,drop=<subject start>,start], stashApply:<ref>, stashPop:<ref>, stashDrop:<ref>, pushTag:<name>, deleteRemoteBranch:<remote>:<name>, undo, copyMessage:<rev>, fetch, pull, push.
// GITATLAS_ACT_OUT=<file> gets the result.
enum LaunchActions {
  static func run(_ spec: String, _ app: AppModel) async {
    var repo: RepoModel?
    for _ in 0..<100 where repo?.graph == nil {
      repo = app.current
      try? await Task.sleep(for: .milliseconds(100))
    }
    guard let repo else { return }
    let parts = spec.components(separatedBy: ":")
    func rev(_ text: String) async -> String { await repo.git.probe(["rev-parse", "--verify", "-q", text])?.trimmingCharacters(in: .whitespacesAndNewlines) ?? text }
    let first = parts.count > 1 ? parts[1] : ""
    switch parts[0] {
    case "checkout":
      let kinds: [String: CheckoutKind] = ["branch": .branch, "remote": .remote, "tag": .tag, "commit": .commit]
      await repo.checkout(kinds[parts.count > 2 ? parts[2] : "branch"] == .commit ? await rev(first) : first, kind: kinds[parts.count > 2 ? parts[2] : "branch"] ?? .branch)
    case "createBranch": await repo.createBranch(from: await rev(first))
    case "createTag": await repo.createTag(at: await rev(first))
    case "renameBranch": await repo.renameBranch(first)
    case "deleteBranch": await repo.deleteBranch(first)
    case "deleteTag": await repo.deleteTag(first)
    case "deleteRemoteBranch": await repo.deleteRemoteBranch(remote: first, name: parts.count > 2 ? parts[2] : "")
    case "pushTag": await repo.pushTag(first)
    case "merge": await repo.merge(first)
    case "rebase": await repo.rebase(onto: first)
    case "releaseNotes":
      await repo.openNotes(from: first)
      // Options to look at: author (group by author), preview, body.
      let looks = (parts.count > 2 ? parts[2] : "").components(separatedBy: ",")
      if looks.contains("author") { repo.notesDialog?.options.group = .author }
      if looks.contains("body") { repo.notesDialog?.options.body = true }
      if looks.contains("preview") { repo.notesDialog?.preview = true }
    case "interactiveRebase":
      await repo.openRebase(onto: first)
      // Edits to make before looking: autosquash, <action>=<subject prefix>, start.
      for step in (parts.count > 2 ? parts[2] : "").components(separatedBy: ",") where !step.isEmpty {
        let pair = step.components(separatedBy: "=")
        if step == "autosquash" {
          repo.editRebase { $0.autosquashed(repo.rebaseDialog?.index ?? [:]) }
        } else if step == "start" {
          await repo.startRebase()
        } else if pair.count == 2, let action = RebaseAction(rawValue: pair[0]), let hash = repo.rebaseDialog?.index.values.first(where: { $0.subject.hasPrefix(pair[1]) })?.hash {
          repo.editRebase { $0.setting(action, for: hash) }
        }
      }
    case "cherryPick": let hash = await rev(first); await repo.cherryPick(hash, isMerge: false)
    case "where": await repo.openWhere(await rev(first))
    case "focus":
      for _ in 0..<50 where repo.refs == nil { try? await Task.sleep(for: .milliseconds(100)) }
      let badge = repo.graph?.rows.lazy.flatMap(\.badges).first { $0.label == first }
      if let badge { repo.focus(on: badge) }
      if let out = ProcessInfo.processInfo.environment["GITATLAS_ACT_OUT"] {
        try? "badge \(badge?.label ?? "none"), tip \(badge.flatMap { repo.tip(of: $0) } ?? "none"), focus \(repo.focus?.text ?? "none")".write(toFile: out, atomically: true, encoding: .utf8)
        return
      }
    case "dragBranch":
      for _ in 0..<50 where repo.refs == nil { try? await Task.sleep(for: .milliseconds(100)) }
      if let tip = repo.refs?.branches.first(where: { $0.name == first })?.hash { repo.branchDrag = BranchDragState(branch: first, tip: tip) }
    case "selectCompare": repo.selectForCompare(await rev(first))
    case "move": await repo.openMove(branch: first, hash: await rev(parts.count > 2 ? parts[2] : "HEAD"))
    case "pick": await repo.openPick(hash: await rev(first), target: parts.count > 2 ? parts[2] : "")
    case "writeMessage": await repo.writeMessage()
    case "revert": let hash = await rev(first); await repo.revert(hash, isMerge: false)
    case "reset": await repo.reset(to: await rev(first), mode: ResetMode(rawValue: parts.count > 2 ? parts[2] : "mixed") ?? .mixed)
    case "stashApply": await repo.applyStash(first)
    case "stashPop": await repo.popStash(first)
    case "stashDrop": await repo.dropStash(first)
    case "undo": await repo.undo()
    case "fetch": await repo.fetch()
    case "pull": await repo.pull()
    case "push": await repo.push()
    case "copyMessage": await repo.copyMessage(of: await rev(first))
    default: break
    }
    // GITATLAS_ACT_OUT=<file> gets what the app said: "failed: <message>" or "done".
    guard let out = ProcessInfo.processInfo.environment["GITATLAS_ACT_OUT"] else { return }
    try? (repo.actionFailure.map { "failed: \($0.message)" } ?? "done").write(toFile: out, atomically: true, encoding: .utf8)
  }
}
