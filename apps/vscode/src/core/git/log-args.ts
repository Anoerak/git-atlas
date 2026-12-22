import type { GraphFilter } from '../model/graph.ts'
import { LOG_FORMAT } from './parse-log.ts'

export function revisionArgs(filter: GraphFilter): string[] {
  if (Array.isArray(filter.branches)) return filter.branches.length > 0 ? filter.branches : ['HEAD']
  // Not --all: it would add notes, bisect and pull-request refs to the graph.
  return ['--branches', ...(filter.remotes ? ['--remotes'] : []), ...(filter.tags ? ['--tags'] : []), 'HEAD']
}

// Asks for one commit more than `limit` so the caller can tell whether more history exists.
export function buildLogArgs(filter: GraphFilter, limit: number): string[] {
  const firstParent = filter.firstParent ? ['--first-parent'] : []
  return ['log', '-z', '--no-color', '--date-order', `--max-count=${limit + 1}`, `--format=${LOG_FORMAT}`, ...firstParent, ...revisionArgs(filter), '--']
}
