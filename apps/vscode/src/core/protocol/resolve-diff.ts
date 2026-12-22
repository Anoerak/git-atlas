import { shortHash } from '../model/commit.ts'
import { splitPath } from '../format/path.ts'
import type { DiffContext, DiffSide, DiffTarget } from './diff-context.ts'

const rev = (revision: string, path: string): DiffSide => ({ kind: 'rev', rev: revision, path })
const empty = (path: string): DiffSide => ({ kind: 'empty', path })

const refLabel = (ref: string): string => (/^[0-9a-f]{40}$/.test(ref) ? shortHash(ref) : ref)

function titleFor(path: string, label: string): string {
  return `${splitPath(path).name} (${label})`
}

export function resolveDiff(context: DiffContext): DiffTarget {
  const { file } = context
  const before = file.oldPath ?? file.path
  const added = file.status === 'A' || file.status === 'U'
  const deleted = file.status === 'D'

  if (context.type === 'commit') {
    const parent = context.parent
    return {
      left: added || !parent ? empty(before) : rev(parent, before),
      right: deleted ? empty(file.path) : rev(context.hash, file.path),
      title: titleFor(file.path, `${parent ? shortHash(parent) : 'none'} ↔ ${shortHash(context.hash)}`),
    }
  }
  if (context.type === 'staged') {
    return { left: added ? empty(before) : rev('HEAD', before), right: deleted ? empty(file.path) : { kind: 'index', path: file.path }, title: titleFor(file.path, 'Index') }
  }
  if (context.type === 'unstaged') {
    return { left: added ? empty(before) : { kind: 'index', path: before }, right: deleted ? empty(file.path) : { kind: 'worktree', path: file.path }, title: titleFor(file.path, 'Working Tree') }
  }
  const from = context.mode === 'merge-base' ? (context.mergeBase ?? context.base) : context.base
  const toWorktree = context.mode === 'working-tree'
  const to: DiffSide = deleted ? empty(file.path) : toWorktree ? { kind: 'worktree', path: file.path } : rev(context.target, file.path)
  const label = `${refLabel(from)} ↔ ${toWorktree ? 'Working Tree' : refLabel(context.target)}`
  return { left: added ? empty(before) : rev(from, before), right: to, title: titleFor(file.path, label) }
}
