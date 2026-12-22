import type { LaneSegment, RowLane } from '../model/graph.ts'
import { laneKey } from './lane-key.ts'

export interface LayoutEntry {
  hash: string
  parents: string[]
  wip: boolean
}

interface Lane {
  hash: string
  color: number
  dashed: boolean
}

export const WIP_COLOR = -1
export const PALETTE_SIZE = 6

export interface Layout {
  rows: RowLane[]
  laneCount: number
}

// Entries arrive newest first and every parent comes after its children, which git log guarantees.
export function layoutGraph(entries: LayoutEntry[], paletteSize = PALETTE_SIZE): Layout {
  const lanes: (Lane | null)[] = []
  let nextColor = 0
  let laneCount = 0
  const takeColor = () => nextColor++ % paletteSize
  const freeSlot = () => {
    const index = lanes.indexOf(null)
    return index < 0 ? lanes.length : index
  }

  const rows = entries.map((entry): RowLane => {
    const before = lanes.map((lane) => (lane ? { ...lane } : null))
    const incoming = before.flatMap((lane, index) => (lane?.hash === entry.hash ? [index] : []))
    const column = incoming[0] ?? freeSlot()
    if (incoming.length === 0) lanes[column] = { hash: entry.hash, color: entry.wip ? WIP_COLOR : takeColor(), dashed: entry.wip }
    const node = lanes[column] as Lane
    const segments: LaneSegment[] = []

    before.forEach((lane, index) => {
      if (!lane) return
      const kind = incoming.includes(index) ? 'in' : 'through'
      segments.push({ kind, from: index, to: kind === 'in' ? column : index, color: lane.color, dashed: lane.dashed, via: laneKey(lane.hash) })
    })

    for (const index of incoming) if (index !== column) lanes[index] = null
    const [first, ...others] = entry.parents
    if (first === undefined) lanes[column] = null
    else {
      const color = node.dashed ? takeColor() : node.color
      lanes[column] = { hash: first, color, dashed: false }
      segments.push({ kind: 'out', from: column, to: column, color: node.dashed ? WIP_COLOR : color, dashed: node.dashed, via: laneKey(first) })
      for (const parent of others) {
        let target = lanes.findIndex((lane) => lane?.hash === parent)
        if (target < 0) {
          target = freeSlot()
          lanes[target] = { hash: parent, color: takeColor(), dashed: false }
        }
        segments.push({ kind: 'out', from: column, to: target, color: (lanes[target] as Lane).color, dashed: false, via: laneKey(parent) })
      }
    }
    laneCount = Math.max(laneCount, lanes.length, column + 1)
    return { column, color: node.color, merge: entry.parents.length > 1, segments }
  })
  return { rows, laneCount }
}
