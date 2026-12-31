import GitAtlasKit

extension NotchController {
  // False leaves the key to the list that has the keyboard.
  func pressed(_ key: NotchKey) -> Bool {
    guard model.isOpen, model.card == nil else { return false }
    let tabs = NotchTab.allCases
    switch key {
    case .tab(let index): model.tab = tabs[index]
    case .tabStep(let step): model.tab = tabs[((tabs.firstIndex(of: model.tab) ?? 0) + step + tabs.count) % tabs.count]
    case .nextRepository:
      app.stepRepository(1)
      model.changeRow = nil
    case .commitBox:
      guard app.current != nil else { return false }
      model.tab = .changes
      model.wantsCommitBox = true
    case .done, .mute:
      guard model.tab == .inbox, let id = app.github.selectedThread, app.github.thread(id: id) != nil else { return false }
      Task { await app.github.markDone([id], mute: key == .mute) }
    case .move, .toggleStage, .stageAll, .unstageAll:
      guard model.tab == .changes, let repo = app.current, let status = repo.status else { return false }
      return pressedInChanges(key, repo: repo, rows: status.rows)
    }
    return true
  }

  private func pressedInChanges(_ key: NotchKey, repo: RepoModel, rows: [(kind: ChangeGroupKind, file: FileChange)]) -> Bool {
    switch key {
    case .move(let step):
      model.changeRow = highlightStep(model.changeRow, by: step, count: rows.count)
    case .toggleStage:
      guard model.changeRow != nil, let index = highlightStep(model.changeRow, by: 0, count: rows.count), rows[index].kind != .conflicted else { return false }
      let row = rows[index]
      Task {
        if row.kind == .staged { await repo.unstage([row.file.oldPath, row.file.path].compactMap { $0 }) } else { await repo.stage([row.file.path]) }
      }
    case .stageAll:
      let paths = rows.filter { $0.kind == .changed || $0.kind == .untracked }.map(\.file.path)
      if !paths.isEmpty { Task { await repo.stage(paths) } }
    case .unstageAll:
      let paths = rows.filter { $0.kind == .staged }.flatMap { [$0.file.oldPath, $0.file.path].compactMap { $0 } }
      if !paths.isEmpty { Task { await repo.unstage(paths) } }
    default: return false
    }
    return true
  }
}
