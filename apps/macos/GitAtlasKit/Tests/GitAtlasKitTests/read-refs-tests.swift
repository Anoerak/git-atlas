import Testing
@testable import GitAtlasKit

private func merged(_ refs: RefsData) -> [String] { refs.branches.filter(\.merged).map(\.name).sorted() }

// main with: "done" merged into it, "open" with a commit of its own, "fresh" just made at its tip and "develop" left behind.
private func scene() async throws -> FixtureRepo {
  let repo = try await FixtureRepo()
  try await repo.commit("base")
  try await repo.sh("branch", "develop")
  try await repo.sh("checkout", "-q", "-b", "done")
  try await repo.commit("done work")
  try await repo.sh("checkout", "-q", "main")
  try await repo.sh("merge", "-q", "--no-ff", "-m", "Merge done", "done")
  try await repo.sh("checkout", "-q", "-b", "open")
  try await repo.commit("open work")
  try await repo.sh("checkout", "-q", "main")
  try await repo.sh("branch", "fresh")
  return repo
}

struct MergedBranchTests {
  @Test func onlyABranchWhoseWorkIsInTheMainBranchIsMerged() async throws {
    let repo = try await scene()
    let refs = try await readRefs(repo.git)
    #expect(merged(refs) == ["done"])
    #expect(refs.mergedBase == "main")
  }

  @Test func theMainBranchIsTheMeasureWhateverIsCheckedOut() async throws {
    let repo = try await scene()
    try await repo.sh("checkout", "-q", "open")
    try await repo.sh("branch", "inside-open", "HEAD")
    try await repo.commit("more open work")
    #expect(merged(try await readRefs(repo.git)) == ["done"])
    try await repo.sh("checkout", "-q", "done")
    #expect(merged(try await readRefs(repo.git)) == [])
  }

  @Test func theRemotesMainBranchIsAskedFirst() async throws {
    let repo = try await scene()
    _ = try await repo.addOrigin()
    try await repo.sh("checkout", "-q", "-b", "unpushed")
    try await repo.commit("not on the remote yet")
    try await repo.sh("checkout", "-q", "main")
    try await repo.sh("merge", "-q", "--no-ff", "-m", "Merge unpushed", "unpushed")
    let refs = try await readRefs(repo.git)
    #expect(refs.mergedBase == "origin/main")
    #expect(merged(refs) == ["done"])
  }

  @Test func withoutAMainBranchNothingIsMerged() async throws {
    let repo = try await FixtureRepo()
    try await repo.commit("base")
    try await repo.sh("branch", "-m", "work")
    try await repo.sh("branch", "other")
    try await repo.commit("ahead")
    let refs = try await readRefs(repo.git)
    #expect(refs.mergedBase == nil)
    #expect(merged(refs) == [])
  }
}
