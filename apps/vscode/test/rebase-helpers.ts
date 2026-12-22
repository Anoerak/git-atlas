import type { RebaseCommit, RebaseKind } from '../src/core/model/rebase.ts'
import { indexCommits } from '../src/core/rebase/plan.ts'

export function commit(hash: string, subject: string, kind: RebaseKind = 'pick', body = ''): RebaseCommit {
  return { hash, subject, body, authorName: 'Ada', authorEmail: 'ada@example.com', authorTime: 1_800_000_000, avatar: '', kind, pushed: false, files: 1, additions: 2, deletions: 1, badges: [] }
}

// Newest first, as the editor receives them: D is the tip, A the first commit above the base.
export const COMMITS = [commit('d', 'Fourth'), commit('c', 'Third', 'pick', 'Third body'), commit('m', 'Merge main', 'merge'), commit('b', 'Second'), commit('a', 'First')]
export const INDEX = indexCommits(COMMITS)
