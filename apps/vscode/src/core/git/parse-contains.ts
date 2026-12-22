export interface ContainingRefs {
  branches: string[]
  remotes: string[]
  tags: string[]
}

const HEADS = 'refs/heads/'
const REMOTES = 'refs/remotes/'
const TAGS = 'refs/tags/'

// Output of `git for-each-ref --contains <commit> --format=%(refname)`, sorted into branches, remote branches and tags.
export function parseContaining(output: string): ContainingRefs {
  const found: ContainingRefs = { branches: [], remotes: [], tags: [] }
  for (const line of output.split('\n').map((text) => text.trim())) {
    if (line.startsWith(HEADS)) found.branches.push(line.slice(HEADS.length))
    else if (line.startsWith(REMOTES) && !line.endsWith('/HEAD')) found.remotes.push(line.slice(REMOTES.length))
    else if (line.startsWith(TAGS)) found.tags.push(line.slice(TAGS.length))
  }
  return found
}

// `git name-rev` answers "main~3" or "fix/x^2"; the branch is what comes before the first step back, and a second-parent hop means no branch of its own.
export function branchOfRev(name: string): string | null {
  const text = name.trim()
  if (text === '' || text === 'undefined' || text.includes('^')) return null
  const [branch] = text.split('~')
  return branch === '' ? null : branch!.replace(/^(heads|remotes)\//, '')
}
