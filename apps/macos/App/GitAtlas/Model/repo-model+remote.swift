import GitAtlasKit

// Pull and push, with the questions the extension asks: how to combine diverged histories, which remote to publish to, and whether to
// force push a branch that was rewritten here.
extension RepoModel {
  func pull() async {
    let git = self.git
    if let waiting = try? await pendingRemoval(git), !waiting.isEmpty, !Prompts.confirm(Confirm.pullAfterRemoval()) { return }
    await perform(String(localized: "Pulling")) {
      guard try await GitAtlasKit.pull(git) == .diverged else { return }
      let branch = await currentBranch(git) ?? String(localized: "The branch")
      let options = [String(localized: "Merge: keeps both histories and adds a merge commit"), String(localized: "Rebase: replays your commits on top, rewriting them")]
      guard let index = Prompts.choose(String(localized: "\(branch) and its upstream branch both have new commits. How should they be combined?"), options: options, action: String(localized: "Pull")) else { return }
      try await combineWithUpstream(git, how: CombineHow.allCases[index])
    }
  }

  func push() async {
    let git = self.git
    await perform(String(localized: "Pushing")) {
      switch try await GitAtlasKit.push(git) {
      case .done: break
      case .needsRemote(let remotes):
        let branch = await currentBranch(git) ?? String(localized: "the branch")
        guard let index = Prompts.choose(String(localized: "Publish \(branch) to which remote?"), options: remotes, action: String(localized: "Publish")) else { return }
        try await publish(git, remote: remotes[index])
      case .rewritten:
        let branch = await currentBranch(git) ?? String(localized: "The branch")
        guard AppDefaults.allowForcePush else {
          say(String(localized: "\(branch) was rewritten here, so pushing it needs a force push, which is off. Turn on \"Allow force push\" in Settings, then push again."))
          return
        }
        guard Prompts.confirm(Confirm.forcePush(branch)) else { return }
        try await forcePushWithLease(git)
      }
    }
  }
}
