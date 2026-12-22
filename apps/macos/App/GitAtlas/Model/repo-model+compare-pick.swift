import GitAtlasKit

extension RepoModel {
  func selectForCompare(_ hash: String) {
    guard hash != wipHash else { return }
    pendingCompare = hash
  }

  func clearCompareSelection() { pendingCompare = nil }

  // The selected commit is the base, the one chosen now is what is compared; the same merge-base view as "Compare with HEAD".
  func compareSelected(with hash: String) async {
    guard let base = pendingCompare else { return }
    pendingCompare = nil
    await openCompare(base: base, target: hash, mode: .mergeBase)
  }
}
