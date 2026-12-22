import type { LaneSegment, RowLane } from '../model/graph.ts'

export interface Geometry {
  rowHeight: number
  laneWidth: number
  padding: number
}

export interface RowPath {
  d: string
  color: number
  dashed: boolean
  // The lane leads to a commit of the focused branch.
  focus: boolean
}

export function laneX(geometry: Geometry, lane: number): number {
  return geometry.padding + lane * geometry.laneWidth + geometry.laneWidth / 2
}

export function graphWidth(geometry: Geometry, laneCount: number): number {
  return geometry.padding * 2 + Math.max(laneCount, 1) * geometry.laneWidth
}

function segmentPath(geometry: Geometry, segment: LaneSegment, column: number): string {
  const height = geometry.rowHeight
  const mid = height / 2
  const from = laneX(geometry, segment.from)
  const to = laneX(geometry, segment.to)
  if (segment.kind === 'through') return `M${from} 0V${height}`
  if (segment.kind === 'in') return from === to ? `M${from} 0V${mid}` : `M${from} 0C${from} ${mid} ${laneX(geometry, column)} 0 ${laneX(geometry, column)} ${mid}`
  return from === to ? `M${from} ${mid}V${height}` : `M${from} ${mid}C${from} ${height} ${to} ${mid} ${to} ${height}`
}

// Segments sharing a colour are joined into one path so a row needs only a few elements; `focus` holds the lane keys of a focused branch.
export function rowPaths(geometry: Geometry, lane: RowLane, focus?: ReadonlySet<string>): RowPath[] {
  const groups = new Map<string, RowPath>()
  for (const segment of lane.segments) {
    const lit = focus?.has(segment.via) ?? false
    const key = `${segment.color}:${segment.dashed}:${lit}`
    const d = segmentPath(geometry, segment, lane.column)
    const group = groups.get(key)
    if (group) group.d += d
    else groups.set(key, { d, color: segment.color, dashed: segment.dashed, focus: lit })
  }
  return [...groups.values()]
}
