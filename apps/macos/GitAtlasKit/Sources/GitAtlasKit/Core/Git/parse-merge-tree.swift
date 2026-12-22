import Foundation

// Output of `git merge-tree --write-tree --name-only --no-messages -z`: the tree id, then each conflicted path.
// Git exits 1 both for conflicts and for refs it cannot merge, so only an output that starts with a tree id counts.
func parseConflicts(_ output: String) -> [String]? {
  guard output.range(of: #"^[0-9a-f]{40,64}\0"#, options: .regularExpression) != nil else { return nil }
  var seen = Set<String>()
  return output.components(separatedBy: "\0").dropFirst().filter { !$0.isEmpty && seen.insert($0).inserted }
}
