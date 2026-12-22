import type { GraphRow, LaneSegment, RowLane } from '../model/graph.ts'
import { bucketOf } from './buckets.ts'

export interface ViewOptions {
  collapseRuns: boolean
  runLength: number
  separators: boolean
}

export interface ListContext {
  now: number
  selected: string | null
  headHash: string | null
  pinned: ReadonlySet<string>
  // Runs the user opened, by the hash of their first commit.
  expanded: ReadonlySet<string>
}

// What the graph list draws: the commits, runs of plain commits folded into one line, and date headings.
export type ListRow =
  | { type: 'commit'; row: GraphRow }
  | { type: 'run'; id: string; rows: GraphRow[] }
  | { type: 'sep'; label: string; count: number; segments: LaneSegment[] }

type Item = Exclude<ListRow, { type: 'sep' }>

export const itemRows = (item: Item): GraphRow[] => (item.type === 'run' ? item.rows : [item.row])

// A commit with one parent, no label and a lane that only goes straight through it, which nobody picked out.
function isPlain(row: GraphRow, context: ListContext): boolean {
  if (row.wip || row.parents.length !== 1 || row.lane.merge || row.badges.length > 0) return false
  if (row.hash === context.selected || row.hash === context.headHash || context.pinned.has(row.hash)) return false
  const { column, segments } = row.lane
  const own = segments.filter((segment) => segment.kind !== 'through')
  return own.length === 2 && own.every((segment) => segment.from === column && segment.to === column)
}

const rankOf = (row: GraphRow, now: number, view: ViewOptions): number => (view.separators ? bucketOf(row.authorTime, now).rank : 0)

function foldRuns(rows: GraphRow[], view: ViewOptions, context: ListContext): Item[] {
  const items: Item[] = []
  let index = 0
  while (index < rows.length) {
    const first = rows[index]!
    let end = index
    if (isPlain(first, context)) {
      while (end + 1 < rows.length) {
        const next = rows[end + 1]!
        const same = isPlain(next, context) && rows[end]!.parents[0] === next.hash && next.lane.column === first.lane.column
        if (!same || rankOf(next, context.now, view) !== rankOf(first, context.now, view)) break
        end++
      }
    }
    const length = end - index + 1
    if (length >= view.runLength) {
      const run = rows.slice(index, end + 1)
      // A run the user opened stays open as separate commits.
      if (context.expanded.has(first.hash)) items.push(...run.map((row): Item => ({ type: 'commit', row })))
      else items.push({ type: 'run', id: first.hash, rows: run })
      index = end + 1
    } else {
      items.push({ type: 'commit', row: first })
      index++
    }
  }
  return items
}

const lanesBelow = (lane: RowLane): LaneSegment[] =>
  lane.segments.filter((segment) => segment.kind !== 'in').map((segment) => ({ kind: 'through', from: segment.to, to: segment.to, color: segment.color, dashed: segment.dashed, via: segment.via }))

function withHeadings(items: Item[], context: ListContext): ListRow[] {
  const list: ListRow[] = []
  let rank = -1
  let current: Extract<ListRow, { type: 'sep' }> | null = null
  let previous: GraphRow | null = null
  for (const item of items) {
    const first = itemRows(item)[0]!
    const bucket = bucketOf(first.wip ? context.now / 1000 : first.authorTime, context.now)
    if (bucket.rank > rank) {
      rank = bucket.rank
      current = { type: 'sep', label: bucket.label, count: 0, segments: previous ? lanesBelow(previous.lane) : [] }
      list.push(current)
    }
    current!.count += itemRows(item).filter((row) => !row.wip).length
    list.push(item)
    previous = itemRows(item).at(-1)!
  }
  return list
}

export function buildListRows(rows: GraphRow[], view: ViewOptions, context: ListContext): ListRow[] {
  const items: Item[] = view.collapseRuns ? foldRuns(rows, view, context) : rows.map((row) => ({ type: 'commit', row }))
  return view.separators ? withHeadings(items, context) : items
}
