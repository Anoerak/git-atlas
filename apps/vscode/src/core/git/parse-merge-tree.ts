const TREE_ID = /^[0-9a-f]{40,64}\0/

// Output of `git merge-tree --write-tree --name-only --no-messages -z`: the tree id, then each conflicted path.
// Git exits 1 both for conflicts and for refs it cannot merge, so only an output that starts with a tree id counts.
export function parseConflicts(output: string): string[] | null {
  if (!TREE_ID.test(output)) return null
  const [, ...paths] = output.split('\0')
  return [...new Set(paths.filter((path) => path !== ''))]
}
