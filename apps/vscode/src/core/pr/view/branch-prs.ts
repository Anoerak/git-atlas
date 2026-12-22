import type { PrRow } from './pr-page.ts'

// The open pull requests whose branch lives in this repository, by branch name, for the chip next to the branch in
// the graph. One from a fork is left out: its branch is not here. When two are open for one branch the newest wins.
export function prsByBranch(rows: readonly PrRow[], repoId: string | null): Map<string, PrRow> {
  const found = new Map<string, PrRow>()
  if (repoId === null) return found
  for (const row of rows) {
    if (row.repoId !== repoId || row.isCrossRepository || row.branch === '') continue
    const known = found.get(row.branch)
    if (!known || Date.parse(row.updatedAt) > Date.parse(known.updatedAt)) found.set(row.branch, row)
  }
  return found
}

// `origin/feature/x` is the remote copy of `feature/x`.
export function branchOfRemote(remoteRef: string): string {
  const slash = remoteRef.indexOf('/')
  return slash < 0 ? remoteRef : remoteRef.slice(slash + 1)
}

// The pull request a ref badge belongs to: the local branch, or the remote copy of it.
export function prOfRef(byBranch: ReadonlyMap<string, PrRow>, label: string, kind: 'head' | 'branch' | 'remote'): PrRow | undefined {
  if (byBranch.size === 0) return undefined
  return byBranch.get(kind === 'remote' ? branchOfRemote(label) : label)
}
