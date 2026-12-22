import type { ChangeStatus, FileChange } from '../model/status.ts'

export interface LineStat {
  additions: number | null
  deletions: number | null
}

const KNOWN = new Set(['M', 'A', 'D', 'R', 'C', 'T'])

// Output of `git diff --name-status -z`.
export function parseNameStatus(output: string): FileChange[] {
  const tokens = output.split('\0')
  const files: FileChange[] = []
  for (let i = 0; i < tokens.length; i++) {
    const code = tokens[i]?.[0]
    if (!code || !KNOWN.has(code)) continue
    const isMove = code === 'R' || code === 'C'
    const first = tokens[++i] ?? ''
    const path = isMove ? (tokens[++i] ?? '') : first
    files.push({ path, oldPath: isMove ? first : null, status: code as ChangeStatus, additions: null, deletions: null })
  }
  return files
}

function count(text: string | undefined): number | null {
  return text === undefined || text === '-' ? null : Number(text)
}

// Output of `git diff --numstat -z`, keyed by the new path.
export function parseNumstat(output: string): Map<string, LineStat> {
  const tokens = output.split('\0')
  const stats = new Map<string, LineStat>()
  for (let i = 0; i < tokens.length; i++) {
    const [added, deleted, ...rest] = (tokens[i] ?? '').split('\t')
    if (added === undefined || deleted === undefined || rest.length === 0) continue
    const inline = rest.join('\t')
    const path = inline === '' ? ((i += 2), (tokens[i] ?? '')) : inline
    stats.set(path, { additions: count(added), deletions: count(deleted) })
  }
  return stats
}

export function withStats(files: FileChange[], stats: Map<string, LineStat>): FileChange[] {
  return files.map((file) => {
    const stat = stats.get(file.path)
    return stat ? { ...file, ...stat } : file
  })
}

export function totalLines(files: FileChange[]): { additions: number; deletions: number } {
  return files.reduce((sum, file) => ({ additions: sum.additions + (file.additions ?? 0), deletions: sum.deletions + (file.deletions ?? 0) }), { additions: 0, deletions: 0 })
}
