import GitAtlasKit

struct WhereDialog {
  var hash: String
  var data: WhereData?
  var error: String?
}

// Where a commit went after it was made: its branches, the merge that brought it into the main branch, and the first tag that has it.
extension RepoModel {
  func openWhere(_ hash: String) async {
    whereSequence += 1
    let sequence = whereSequence
    whereDialog = WhereDialog(hash: hash)
    do {
      let data = try await readWhere(git, hash: hash)
      if sequence == whereSequence { whereDialog?.data = data }
    } catch {
      if sequence == whereSequence { whereDialog?.error = RepoModel.describe(error) }
    }
  }

  func closeWhere() {
    whereSequence += 1
    whereDialog = nil
  }

  func copyWhere() {
    guard let text = whereDialog?.data?.text else { return }
    copy(text)
  }
}
