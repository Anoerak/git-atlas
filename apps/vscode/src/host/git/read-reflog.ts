import type { ReflogData } from '../../core/model/reflog.ts'
import { REFLOG_LIMIT } from '../../core/model/reflog.ts'
import { readEntries } from '../../core/reflog/annotate.ts'
import { REFLOG_FORMAT } from '../../core/reflog/parse.ts'
import { planUndo } from '../../core/reflog/undo-plan.ts'
import type { GitRunner } from './git-runner.ts'

// Where HEAD has been, newest first, and what undoing the newest move would do. A repository without commits has no reflog.
export async function readReflog(git: GitRunner): Promise<ReflogData> {
  const [text, name] = await Promise.all([
    git.probe(['reflog', 'show', '--date=unix', `--format=${REFLOG_FORMAT}`, `--max-count=${REFLOG_LIMIT}`, 'HEAD', '--']),
    git.probe(['symbolic-ref', '--short', '-q', 'HEAD']),
  ])
  const branch = name?.trim() || null
  const entries = readEntries(text ?? '', branch)
  const { plan, reason } = planUndo(entries)
  return { branch, entries, undo: plan, undoReason: reason }
}
