import type { CommitWithBody } from '../model/commit.ts'

export interface PullRequestGroup {
  title: string
  number: number | null
  merge: CommitWithBody
  commits: CommitWithBody[]
}

export interface PullRequestSplit {
  groups: PullRequestGroup[]
  // Commits that came in outside any merge, such as direct pushes or squash merges.
  other: CommitWithBody[]
}

const GITHUB_MERGE = /^Merge pull request #(\d+) from [^/\s]+\/(.+)$/
const BRANCH_MERGE = /^Merge (?:remote-tracking )?branch '([^']+)'/

const isMerge = (commit: CommitWithBody): boolean => commit.parents.length > 1

// A GitHub merge commit carries the pull request title in its body; the branch name is the fallback.
export function mergeTitle(commit: CommitWithBody): { title: string; number: number | null } {
  const github = GITHUB_MERGE.exec(commit.subject)
  if (github) {
    const firstLine = commit.body.split('\n')[0]!.trim().replace(/\.$/, '')
    return { title: firstLine === '' ? github[2]! : firstLine, number: Number(github[1]) }
  }
  return { title: BRANCH_MERGE.exec(commit.subject)?.[1] ?? commit.subject, number: null }
}

// The commits of the range that can be reached from `start`, following parents.
function reach(start: string, byHash: Map<string, CommitWithBody>): Set<string> {
  const seen = new Set<string>()
  const stack = [start]
  for (let hash = stack.pop(); hash !== undefined; hash = stack.pop()) {
    const commit = byHash.get(hash)
    if (!commit || seen.has(hash)) continue
    seen.add(hash)
    stack.push(...commit.parents)
  }
  return seen
}

// A merge owns what its later parents bring in on top of its first parent. The newest merge claims a commit first,
// and merges that happen inside a pull request (such as main merged into the branch) are not headings of their own.
export function splitByPullRequest(commits: CommitWithBody[]): PullRequestSplit {
  const byHash = new Map(commits.map((commit) => [commit.hash, commit]))
  const claimed = new Set<string>()
  const groups: PullRequestGroup[] = []
  for (const merge of commits.filter(isMerge)) {
    if (claimed.has(merge.hash)) continue
    const [first, ...others] = merge.parents
    const onMainLine = reach(first!, byHash)
    const owned = new Set(others.flatMap((parent) => [...reach(parent, byHash)]).filter((hash) => !onMainLine.has(hash) && !claimed.has(hash)))
    owned.forEach((hash) => claimed.add(hash))
    claimed.add(merge.hash)
    const members = commits.filter((commit) => owned.has(commit.hash) && !isMerge(commit))
    if (members.length > 0) groups.push({ ...mergeTitle(merge), merge, commits: members })
  }
  return { groups, other: commits.filter((commit) => !claimed.has(commit.hash) && !isMerge(commit)) }
}
