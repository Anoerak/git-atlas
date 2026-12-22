import type { CommitRecord } from '../model/commit.ts'
import type { GraphData, GraphRow, WipSummary } from '../model/graph.ts'
import { WIP_HASH } from '../model/graph.ts'
import type { RefsData } from '../model/ref.ts'
import { badgesFor, indexBadges } from './badges.ts'
import { layoutGraph } from './layout.ts'
import type { LayoutEntry } from './layout.ts'

export interface RowsInput {
  commits: CommitRecord[]
  refs: RefsData
  wip: WipSummary | null
  hasMore: boolean
  showTags: boolean
  showStashes: boolean
  // Lays the graph out with the first parent of each commit only, to match a log that was asked for first parents.
  firstParent?: boolean
  avatarKey: (email: string) => string
}

export function buildGraphRows(input: RowsInput): GraphData {
  const { commits, refs, wip } = input
  const headHash = refs.head.hash
  const entries: LayoutEntry[] = commits.map((commit) => ({ hash: commit.hash, parents: input.firstParent ? commit.parents.slice(0, 1) : commit.parents, wip: false }))
  const wipParents = headHash ? [headHash] : []
  if (wip) entries.unshift({ hash: WIP_HASH, parents: wipParents, wip: true })

  const layout = layoutGraph(entries)
  const index = indexBadges(refs, input.showTags, input.showStashes)
  const offset = wip ? 1 : 0
  const rows: GraphRow[] = []

  if (wip) {
    rows.push({ hash: WIP_HASH, parents: wipParents, subject: '', authorName: '', avatar: '', authorTime: 0, badges: [], lane: layout.rows[0]!, wip })
  }
  commits.forEach((commit, i) => {
    rows.push({ hash: commit.hash, parents: commit.parents, subject: commit.subject, authorName: commit.authorName, avatar: input.avatarKey(commit.authorEmail), authorTime: commit.authorTime, badges: badgesFor(commit.hash, index), lane: layout.rows[i + offset]!, wip: null })
  })
  return { rows, laneCount: layout.laneCount, hasMore: input.hasMore, headHash, headName: refs.head.name }
}
