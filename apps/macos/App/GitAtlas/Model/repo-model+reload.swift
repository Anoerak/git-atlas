import GitAtlasKit

extension RepoModel {
  // One read at a time: a change that arrives while reading asks for one more read when this one ends.
  func reload() async {
    if reloading {
      dirty = true
      return
    }
    reloading = true
    repeat {
      dirty = false
      do {
        if isActive {
          async let nextGraph = readGraph(git, filter: filter, limit: limit)
          async let nextStatus = readStatus(git)
          async let nextRefs = readRefs(git)
          (graph, status, refs) = try await (nextGraph, nextStatus, nextRefs)
        } else {
          status = try await readStatus(git)
        }
        failure = nil
      } catch {
        failure = RepoModel.describe(error)
      }
    } while dirty
    reloading = false
    onStatus?(self)
    if isActive { checkStagedSecrets() }
    await refreshSelection()
    await refreshDiff()
  }

  func select(_ hash: String?) async {
    selectedHash = hash
    await refreshSelection()
  }

  // The head commit is selected until something else is; a commit that left the graph deselects.
  private func refreshSelection() async {
    guard let graph else { return }
    var hash = selectedHash
    let isHit = searchOpen && searchState.result?.hits.contains(where: { $0.hash == hash }) == true
    if hash == nil || (!isHit && !graph.rows.contains(where: { $0.hash == hash })) { hash = graph.headHash }
    if hash != selectedHash { selectedHash = hash }
    guard let hash, hash != wipHash else {
      selected = nil
      return
    }
    if selected?.detail.hash == hash { return }
    selected = try? await readCommit(git, hash: hash)
  }

  func repage() async {
    limit = RepoModel.pageSize
    await reload()
  }

  func showMore() async {
    limit += RepoModel.pageSize
    await reload()
  }

  func setFilter(_ next: GraphFilter) async {
    filter = next
    AppDefaults.graphFilter = next
    limit = RepoModel.pageSize
    await reload()
  }

  static func describe(_ error: Error) -> String {
    (error as? GitError)?.message ?? (error as? ActionRefused)?.message ?? "\(error)"
  }
}
