import { buildListRows } from '../../core/graph/list-rows.ts'
import type { ListRow } from '../../core/graph/list-rows.ts'
import type { GraphData } from '../../core/model/graph.ts'
import { state, update } from '../state/store.ts'

const HOUR_MS = 3_600_000

let cache: { graph: GraphData; key: string; rows: ListRow[] } | null = null

// What the graph list draws: the loaded commits with the view options applied. The same array comes back until something it depends on changes.
export function listRows(): ListRow[] {
  const graph = state.graph
  if (!graph) return []
  const { collapseRuns, runLength, separators } = state.prefs
  // The selected commit splits a run, so it matters only while runs are folded; headings change with the hour.
  const key = [
    collapseRuns,
    runLength,
    separators,
    state.expandedRuns.join(','),
    state.pins.map((pin) => pin.hash).join(','),
    collapseRuns ? state.selected : '',
    collapseRuns ? graph.headHash : '',
    separators ? Math.floor(Date.now() / HOUR_MS) : '',
  ].join('|')
  if (cache?.graph === graph && cache.key === key) return cache.rows
  const rows = buildListRows(graph.rows, { collapseRuns, runLength, separators }, {
    now: Date.now(),
    selected: state.selected,
    headHash: graph.headHash,
    pinned: new Set(state.pins.map((pin) => pin.hash)),
    expanded: new Set(state.expandedRuns),
  })
  cache = { graph, key, rows }
  return rows
}

// The position in the list of the item that holds a commit, or -1.
export function indexOfHash(hash: string | null): number {
  if (!hash) return -1
  return listRows().findIndex((item) => (item.type === 'commit' ? item.row.hash === hash : item.type === 'run' && item.rows.some((row) => row.hash === hash)))
}

export function expandRun(id: string): void {
  if (!state.expandedRuns.includes(id)) update({ expandedRuns: [...state.expandedRuns, id] })
}
