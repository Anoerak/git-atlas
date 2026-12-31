import GitAtlasKit

extension RepoModel {
  func showDiff(_ target: DiffTarget) async {
    if diffTarget != target { diff = nil }
    diffTarget = target
    await loadDiff()
  }

  var hasDiffToToggle: Bool { diffTarget != nil || lastDiff != nil }

  // The diff that was closed last comes back; one whose file has no change left closes again.
  func toggleDiff() async {
    if diffTarget != nil { return closeDiff() }
    guard let lastDiff else { return }
    await showDiff(lastDiff)
    await refreshDiff()
  }

  func closeDiff() {
    lastDiff = diffTarget ?? lastDiff
    diffTarget = nil
    diff = nil
    diffFailure = nil
  }

  private func loadDiff() async {
    guard let target = diffTarget else { return }
    do {
      let next = try await readDiff(git, target)
      guard diffTarget == target else { return }
      diff = next
      diffFailure = nil
    } catch {
      guard diffTarget == target else { return }
      diff = nil
      diffFailure = RepoModel.describe(error)
    }
  }

  // After a read of the status, a diff of the working tree stays on its file: in the same group while the file is in it, in another
  // group after a stage or an unstage, and closed once the file has no change left.
  func refreshDiff() async {
    guard let target = diffTarget, target.isWorkingTree, let status else { return }
    let path = target.file.path
    func find(_ files: [FileChange]) -> FileChange? { files.first { $0.path == path } }
    let found: [DiffTarget] = [
      find(status.conflicted).map(DiffTarget.conflicted), find(status.staged).map(DiffTarget.staged),
      find(status.changed).map(DiffTarget.unstaged), find(status.untracked).map(DiffTarget.untracked),
    ].compactMap { $0 }
    guard let next = found.first(where: { sameGroup($0, target) }) ?? found.first else {
      closeDiff()
      return
    }
    diffTarget = next
    await loadDiff()
  }

  private func sameGroup(_ a: DiffTarget, _ b: DiffTarget) -> Bool {
    switch (a, b) {
    case (.staged, .staged), (.unstaged, .unstaged), (.untracked, .untracked), (.conflicted, .conflicted): true
    default: false
    }
  }
}
