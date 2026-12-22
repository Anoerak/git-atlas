import { buildLogArgs } from '../../core/git/log-args.ts'
import { parseLog } from '../../core/git/parse-log.ts'
import { buildGraphRows } from '../../core/graph/rows.ts'
import type { GraphData, GraphFilter, WipSummary } from '../../core/model/graph.ts'
import { avatarKey } from './avatar-key.ts'
import type { GitRunner } from './git-runner.ts'
import { readRefs } from './read-refs.ts'
import { readParsedStatus } from './read-status.ts'

async function readWip(git: GitRunner): Promise<WipSummary | null> {
  const status = await readParsedStatus(git)
  const changed = status.changed.length + status.conflicted.length
  return status.staged.length + changed + status.untracked.length === 0 ? null : { staged: status.staged.length, changed, untracked: status.untracked.length }
}

export async function readGraph(git: GitRunner, filter: GraphFilter, limit: number): Promise<GraphData> {
  const [logText, refs, wip] = await Promise.all([
    // An unborn branch has no commits, which git reports as an error.
    git.probe(buildLogArgs(filter, limit)),
    readRefs(git),
    readWip(git),
  ])
  const all = parseLog(logText ?? '')
  const commits = all.slice(0, limit)
  return buildGraphRows({ commits, refs, wip, hasMore: all.length > limit, showTags: filter.tags, showStashes: filter.stashes, firstParent: filter.firstParent === true, avatarKey })
}
