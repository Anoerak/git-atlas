import Foundation

private func exists(_ path: String) -> Bool { FileManager.default.fileExists(atPath: path) }

private func read(_ path: String) -> String {
  ((try? String(contentsOfFile: path, encoding: .utf8)) ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
}

private func ontoLabel(_ git: GitRunner, _ hash: String) async -> String {
  let names = await git.probe(["for-each-ref", "--points-at", hash, "--format=%(refname:short)", "refs/heads", "refs/remotes"])?.components(separatedBy: "\n").filter { !$0.isEmpty }
  return names?.first ?? shortHash(hash)
}

// Where a rebase that stopped stands, from the files git keeps in the repository while it runs.
func readRebaseProgress(_ git: GitRunner, conflicted: Int) async -> RebaseProgress? {
  guard let gitDir = await absoluteGitDir(git) else { return nil }
  let merge = "\(gitDir)/rebase-merge"
  let apply = "\(gitDir)/rebase-apply"
  let isMerge = exists(merge)
  guard isMerge || exists(apply) else { return nil }
  let dir = isMerge ? merge : apply

  let step = read("\(dir)/\(isMerge ? "msgnum" : "next")")
  let total = read("\(dir)/\(isMerge ? "end" : "last")")
  let head = read("\(dir)/head-name")
  let onto = read("\(dir)/onto")
  let stopped = isMerge ? read("\(dir)/stopped-sha") : ""
  let done = isMerge ? read("\(dir)/done") : ""
  let lastCommand = done.components(separatedBy: "\n").last?.trimmingCharacters(in: .whitespaces).components(separatedBy: " ").first ?? ""
  let subject = stopped.isEmpty ? "" : (await git.probe(["log", "-1", "--format=%s", stopped, "--"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
  let branch = head.hasPrefix("refs/heads/") ? String(head.dropFirst("refs/heads/".count)) : head
  return RebaseProgress(
    step: Int(step) ?? 0,
    total: Int(total) ?? 0,
    branch: branch.isEmpty ? nil : branch,
    onto: onto.isEmpty ? "" : await ontoLabel(git, onto),
    stoppedHash: stopped.isEmpty ? nil : stopped,
    stoppedSubject: subject,
    reason: conflicted > 0 ? .conflict : (lastCommand == "edit" || lastCommand == "e" ? .edit : .failed),
    autostash: exists("\(dir)/autostash")
  )
}
