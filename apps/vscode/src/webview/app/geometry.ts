import type { Geometry } from '../../core/graph/geometry.ts'
import { GRAPH_PADDING, LANE_WIDTH, SIDEBAR_ROW_HEIGHT, WIDE_ROW_HEIGHT } from '../constants.ts'
import type { Mode } from '../state/app-state.ts'

export function geometryFor(mode: Mode): Geometry {
  return { rowHeight: mode === 'wide' ? WIDE_ROW_HEIGHT : SIDEBAR_ROW_HEIGHT, laneWidth: LANE_WIDTH, padding: GRAPH_PADDING }
}
