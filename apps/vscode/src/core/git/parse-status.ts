import type { ChangeStatus, FileChange } from '../model/status.ts'

export interface ParsedStatus {
  branch: string | null
  upstream: string | null
  headHash: string | null
  ahead: number
  behind: number
  staged: FileChange[]
  changed: FileChange[]
  untracked: FileChange[]
  conflicted: FileChange[]
}

const LETTERS = new Set(['M', 'A', 'D', 'R', 'C', 'T'])

function change(status: ChangeStatus, path: string, oldPath: string | null = null): FileChange {
  return { path, oldPath, status, additions: null, deletions: null }
}

function letter(code: string | undefined): ChangeStatus | null {
  return code && LETTERS.has(code) ? (code as ChangeStatus) : null
}

function applyHeader(result: ParsedStatus, line: string): void {
  const [, key, ...rest] = line.split(' ')
  const value = rest.join(' ')
  if (key === 'branch.oid') result.headHash = value === '(initial)' ? null : value
  else if (key === 'branch.head') result.branch = value === '(detached)' ? null : value
  else if (key === 'branch.upstream') result.upstream = value
  else if (key === 'branch.ab') {
    const match = /\+(\d+) -(\d+)/.exec(value)
    result.ahead = match ? Number(match[1]) : 0
    result.behind = match ? Number(match[2]) : 0
  }
}

function addEntry(result: ParsedStatus, xy: string, path: string, oldPath: string | null): void {
  const index = letter(xy[0])
  const tree = letter(xy[1])
  if (index) result.staged.push(change(index, path, oldPath))
  if (tree) result.changed.push(change(tree, path, oldPath))
}

// Output of `git status --porcelain=v2 -z --branch --untracked-files=all`.
export function parseStatus(output: string): ParsedStatus {
  const result: ParsedStatus = { branch: null, upstream: null, headHash: null, ahead: 0, behind: 0, staged: [], changed: [], untracked: [], conflicted: [] }
  const records = output.split('\0')
  for (let i = 0; i < records.length; i++) {
    const record = records[i] ?? ''
    if (record.startsWith('# ')) applyHeader(result, record)
    else if (record.startsWith('1 ')) {
      const fields = record.split(' ')
      addEntry(result, fields[1] ?? '', fields.slice(8).join(' '), null)
    } else if (record.startsWith('2 ')) {
      const fields = record.split(' ')
      addEntry(result, fields[1] ?? '', fields.slice(9).join(' '), records[++i] ?? null)
    } else if (record.startsWith('u ')) result.conflicted.push(change('X', record.split(' ').slice(10).join(' ')))
    else if (record.startsWith('? ')) result.untracked.push(change('U', record.slice(2)))
  }
  return result
}
