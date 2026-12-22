import { laneX, rowPaths } from '../../core/graph/geometry.ts'
import type { Geometry } from '../../core/graph/geometry.ts'
import type { GraphRow, LaneSegment } from '../../core/model/graph.ts'
import { HALO_RADIUS, MERGE_NODE_RADIUS, NODE_RADIUS, SVG_NS } from '../constants.ts'

function shape<K extends keyof SVGElementTagNameMap>(tag: K, className: string, color: number): SVGElementTagNameMap[K] {
  const element = document.createElementNS(SVG_NS, tag)
  element.setAttribute('class', className)
  element.setAttribute('data-color', String(color))
  return element
}

function circle(className: string, color: number, x: number, y: number, radius: number): SVGCircleElement {
  const node = shape('circle', className, color)
  node.setAttribute('cx', String(x))
  node.setAttribute('cy', String(y))
  node.setAttribute('r', String(radius))
  return node
}

const FOLD_HALF_WIDTH = 7
const FOLD_HALF_HEIGHT = 5
const FOLD_DOT_SPACING = 3

// The lanes of one row; the ones that lead to a commit of the focused branch are marked, so CSS can dim the rest.
function lanePaths(geometry: Geometry, lane: GraphRow['lane'], focus: ReadonlySet<string> | null): SVGElement[] {
  return rowPaths(geometry, lane, focus ?? undefined).map((path) => {
    const classes = ['ui-lane', path.dashed ? 'ui-lane--dashed' : '', path.focus ? 'ui-lane--lit' : ''].filter(Boolean).join(' ')
    const element = shape('path', classes, path.color)
    element.setAttribute('d', path.d)
    return element
  })
}

function size(svg: SVGSVGElement, geometry: Geometry, width: number, focus: ReadonlySet<string> | null): void {
  svg.setAttribute('width', String(width))
  svg.setAttribute('height', String(geometry.rowHeight))
  if (focus) svg.dataset.focus = ''
  else delete svg.dataset.focus
}

// A folded run: the lane of its first commit, with a pill of three dots where the node would be.
export function drawRunGraph(svg: SVGSVGElement, row: GraphRow, geometry: Geometry, width: number, focus: ReadonlySet<string> | null): void {
  size(svg, geometry, width, focus)
  const x = laneX(geometry, row.lane.column)
  const y = geometry.rowHeight / 2
  const pill = shape('rect', 'ui-fold', row.lane.color)
  pill.setAttribute('x', String(x - FOLD_HALF_WIDTH))
  pill.setAttribute('y', String(y - FOLD_HALF_HEIGHT))
  pill.setAttribute('width', String(FOLD_HALF_WIDTH * 2))
  pill.setAttribute('height', String(FOLD_HALF_HEIGHT * 2))
  pill.setAttribute('rx', '4')
  const dots = [-FOLD_DOT_SPACING, 0, FOLD_DOT_SPACING].map((offset) => circle('ui-fold__dot', row.lane.color, x + offset, y, 0.9))
  svg.replaceChildren(...lanePaths(geometry, row.lane, focus), pill, ...dots)
}

// A date heading: only the lanes that run past it.
export function drawSepGraph(svg: SVGSVGElement, segments: LaneSegment[], geometry: Geometry, width: number, focus: ReadonlySet<string> | null): void {
  size(svg, geometry, width, focus)
  svg.replaceChildren(...lanePaths(geometry, { column: 0, color: 0, merge: false, segments }, focus))
}

// Draws the lanes and the node of one row. Halo and selection are toggled with CSS on the row.
export function drawRowGraph(svg: SVGSVGElement, row: GraphRow, geometry: Geometry, width: number, focus: ReadonlySet<string> | null = null): void {
  size(svg, geometry, width, focus)
  const children: SVGElement[] = lanePaths(geometry, row.lane, focus)
  const x = laneX(geometry, row.lane.column)
  const y = geometry.rowHeight / 2
  const color = row.wip ? -1 : row.lane.color
  const hollow = row.wip !== null || row.lane.merge
  children.push(circle('ui-halo', color, x, y, HALO_RADIUS))
  const nodeClass = hollow ? (row.wip ? 'ui-node ui-node--hollow ui-node--dashed' : 'ui-node ui-node--hollow') : 'ui-node'
  children.push(circle(nodeClass, color, x, y, hollow ? MERGE_NODE_RADIUS : NODE_RADIUS))
  svg.replaceChildren(...children)
}
