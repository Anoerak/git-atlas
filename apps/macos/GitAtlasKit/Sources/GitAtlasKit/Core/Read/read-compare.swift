import Foundation

private let listLimit = 200
private let incomingList = 5
private let noWriteTree: Int32 = 129

func diffRevisions(_ base: String, _ target: String, _ mode: CompareMode) -> [String] {
  switch mode {
  case .workingTree: [base]
  case .mergeBase: ["\(base)...\(target)"]
  case .tips: [base, target]
  }
}

private func listCommits(_ git: GitRunner, _ range: String) async throws -> [CommitRecord] {
  parseLog(try await git.run(["log", "-z", "--no-color", "--date-order", "--max-count=\(listLimit)", "--format=\(logFormat)", range, "--"]))
}

private func countCommits(_ git: GitRunner, _ range: String) async -> Int {
  Int((await git.probe(["rev-list", "--count", range, "--"]))?.trimmingCharacters(in: .whitespacesAndNewlines) ?? "") ?? 0
}

func totalLines(_ files: [FileChange]) -> (additions: Int, deletions: Int) {
  files.reduce(into: (0, 0)) { $0.0 += $1.additions ?? 0; $0.1 += $1.deletions ?? 0 }
}

public func readCompare(_ git: GitRunner, base: String, target: String, mode: CompareMode) async throws -> CompareData {
  async let inTarget = listCommits(git, "\(base)..\(target)")
  async let inBase = listCommits(git, "\(target)..\(base)")
  async let targetCount = countCommits(git, "\(base)..\(target)")
  async let baseCount = countCommits(git, "\(target)..\(base)")
  async let mergeBase = git.probe(["merge-base", base, target])
  let files = try await readDiffFiles(git, diffRevisions(base, target, mode))
  let lines = totalLines(files)
  let tip = (try await inTarget, try await inBase)
  let merge = await mergeBase?.trimmingCharacters(in: .whitespacesAndNewlines)
  return CompareData(base: base, target: target, mode: mode, mergeBase: merge?.isEmpty == false ? merge : nil, onlyInTarget: tip.0, onlyInBase: tip.1,
                     targetCount: await targetCount, baseCount: await baseCount, files: files, additions: lines.additions, deletions: lines.deletions)
}

struct Trial {
  var supported = true
  var conflicts: [String] = []
  var error: String?
}

// Git prints conflicts on stdout and exits 1; an unknown option exits 129, which means git is older than 2.38.
func tryMerge(_ git: GitRunner, _ base: String, _ target: String) async -> Trial {
  do {
    _ = try await git.run(["merge-tree", "--write-tree", "--name-only", "--no-messages", "-z", base, target])
    return Trial()
  } catch let error as GitError {
    if error.code == noWriteTree { return Trial(supported: false) }
    if error.code == 1, let conflicts = parseConflicts(error.stdout) { return Trial(conflicts: conflicts) }
    var text = error.message
    for prefix in ["fatal: ", "merge-tree: "] where text.hasPrefix(prefix) { text = String(text.dropFirst(prefix.count)) }
    return Trial(error: text)
  } catch {
    return Trial(error: "\(error)")
  }
}

// Works out what `git merge <target>` on `base` would do, without touching the index, the work tree or any ref.
public func readMergePreview(_ git: GitRunner, base: String, target: String) async throws -> MergePreview {
  let fastForward = await git.probe(["merge-base", "--is-ancestor", base, target]) != nil
  async let trial = fastForward ? Trial() : tryMerge(git, base, target)
  async let incoming = git.run(["log", "--format=%H", "--max-count=\(incomingList)", "\(base)..\(target)", "--"])
  async let count = countCommits(git, "\(base)..\(target)")
  // Unrelated histories have no merge base to diff from; tryMerge already says why.
  async let files = (try? await readDiffFiles(git, ["\(base)...\(target)"])) ?? []
  async let status = readStatus(git)
  let (found, listed, total, changed, dirty) = (await trial, try await incoming, await count, await files, try await status)
  let lines = totalLines(changed)
  let touched = Set(changed.flatMap { [$0.path] + ($0.oldPath.map { [$0] } ?? []) })
  let all = (dirty.staged + dirty.changed + dirty.untracked + dirty.conflicted).map(\.path)
  return MergePreview(supported: found.supported, base: base, target: target, conflicts: found.conflicts, error: found.error,
                      incoming: listed.components(separatedBy: "\n").filter { !$0.isEmpty }, incomingCount: total, files: changed.count,
                      additions: lines.additions, deletions: lines.deletions, fastForward: fastForward, overlap: all.filter { touched.contains($0) },
                      staged: dirty.staged.map(\.path), uncommitted: all.count)
}
