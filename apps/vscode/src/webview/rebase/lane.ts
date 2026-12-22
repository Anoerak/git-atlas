const SVG = 'http://www.w3.org/2000/svg'
export const ROW_HEIGHT = 54
const WIDTH = 44
const CENTER_X = 22
const CENTER_Y = ROW_HEIGHT / 2
const RADIUS = 5

const BRANCH = 'var(--ga-lane-0)'
const JOINED = 'var(--ga-lane-2)'
const BASE = 'var(--ga-lane-1)'

export type Node = 'fill' | 'ring' | 'dropped'

export interface LaneShape {
  first: boolean
  last: boolean
  joinUp: boolean
  joinDown: boolean
  node: Node
  // The base row draws its own colour.
  base?: boolean
}

function element<K extends keyof SVGElementTagNameMap>(name: K, attributes: Record<string, string>): SVGElementTagNameMap[K] {
  const node = document.createElementNS(SVG, name)
  for (const [key, value] of Object.entries(attributes)) node.setAttribute(key, value)
  return node
}

const line = (from: number, to: number, color: string) => element('path', { d: `M${CENTER_X} ${from}V${to}`, stroke: color, 'stroke-width': '2', fill: 'none' })

// The lane of one row: a line above and below the node, teal where a squash joins two commits.
export function fillLane(svg: SVGElement, shape: LaneShape): void {
  svg.setAttribute('width', String(WIDTH))
  svg.setAttribute('height', String(ROW_HEIGHT))
  const color = shape.base ? BASE : shape.joinUp || shape.joinDown ? JOINED : BRANCH
  const parts: SVGElement[] = []
  if (!shape.first) parts.push(line(0, CENTER_Y, shape.joinUp ? JOINED : BRANCH))
  if (!shape.last) parts.push(line(CENTER_Y, ROW_HEIGHT, shape.joinDown ? JOINED : BRANCH))
  const circle = { cx: String(CENTER_X), cy: String(CENTER_Y), r: String(RADIUS) }
  if (shape.node === 'fill') parts.push(element('circle', { ...circle, fill: color }))
  else if (shape.node === 'ring') parts.push(element('circle', { ...circle, fill: 'var(--ga-bg)', stroke: color, 'stroke-width': '2' }))
  else parts.push(element('circle', { ...circle, fill: 'var(--ga-bg)', stroke: 'var(--ga-dim)', 'stroke-width': '1.6', 'stroke-dasharray': '2 2' }))
  svg.replaceChildren(...parts)
}
