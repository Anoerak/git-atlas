import { revisionArgs } from '../../core/git/log-args.ts'
import type { GraphFilter } from '../../core/model/graph.ts'
import type { GitRunner } from './git-runner.ts'

// The position of `hash` in the order the graph lists commits, or -1 when the graph does not contain it.
export async function locateCommit(git: GitRunner, filter: GraphFilter, hash: string): Promise<number> {
  const list = await git.run(['rev-list', '--date-order', ...revisionArgs(filter), '--'])
  return list.split('\n').indexOf(hash)
}
