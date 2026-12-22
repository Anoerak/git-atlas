import GitAtlasKit

// The two refs being compared, how, and what git says about them.
struct CompareState: Equatable {
  var base: String?
  var target: String?
  var mode = CompareMode.tips
  var data: CompareData?
  var preview: MergePreview?
  var loading = false
  var failure: String?
}

extension RepoModel {
  // Compares `target` with `base`; the Compare view reads the answer.
  func openCompare(base: String?, target: String?, mode: CompareMode? = nil) async {
    if let base { compareState.base = base }
    if let target { compareState.target = target }
    if let mode { compareState.mode = mode }
    await runCompare()
  }

  func swapCompare() async {
    (compareState.base, compareState.target) = (compareState.target, compareState.base)
    await runCompare()
  }

  func runCompare() async {
    compareSequence += 1
    let sequence = compareSequence
    guard let base = compareState.base, let target = compareState.target else {
      compareState.data = nil
      compareState.preview = nil
      return
    }
    let mode = compareState.mode
    compareState.loading = true
    compareState.failure = nil
    do {
      async let data = readCompare(git, base: base, target: target, mode: mode)
      async let preview = readMergePreview(git, base: base, target: target)
      let (nextData, nextPreview) = try await (data, preview)
      guard sequence == compareSequence else { return }
      compareState.data = nextData
      compareState.preview = nextPreview
    } catch {
      guard sequence == compareSequence else { return }
      compareState.data = nil
      compareState.preview = nil
      compareState.failure = RepoModel.describe(error)
    }
    compareState.loading = false
  }
}

extension AppModel {
  // Opens the Compare view on two refs: the current branch is the base unless one is given.
  func compare(_ target: String, with base: String? = nil, in repo: RepoModel) {
    selectedPath = repo.path
    place = .git
    section = .compare
    Task { await repo.openCompare(base: base ?? repo.headName ?? "HEAD", target: target, mode: .tips) }
  }
}
