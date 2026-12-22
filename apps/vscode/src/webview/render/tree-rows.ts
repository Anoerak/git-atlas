import { shortName } from '../../core/format/name.ts'
import { rowTime } from '../../core/format/time.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { LaneSegment } from '../../core/model/graph.ts'
import type { GraphRow } from '../../core/model/graph.ts'
import { fillAvatar } from '../dom/avatar.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { drawRunGraph, drawSepGraph } from './graph-svg.ts'
import type { RowContext } from './graph-row.ts'

const MAX_STACK = 3

export const createRunRow = (): HTMLElement => cloneTemplate('t-run-row')
export const createSepRow = (): HTMLElement => cloneTemplate('t-sep-row')

// The distinct authors of a run as overlapping pictures, then the first name and how many others there are.
function people(host: HTMLElement, rows: GraphRow[]): void {
  const authors = [...new Map(rows.map((row) => [row.authorName, row])).values()]
  host.replaceChildren(
    ...authors.slice(0, MAX_STACK).map((row) => {
      const avatar = document.createElement('span')
      avatar.className = 'ui-avatar'
      fillAvatar(avatar, row.authorName, row.avatar)
      return avatar
    }),
  )
  const name = document.createElement('span')
  name.className = 'ui-run__name'
  name.textContent = `${shortName(authors[0]?.authorName ?? '')}${authors.length > 1 ? ` +${authors.length - 1}` : ''}`
  host.append(name)
}

export function fillRunRow(element: HTMLElement, rows: GraphRow[], focus: ReadonlySet<string> | null, context: RowContext): void {
  const newest = rows[0]!
  element.dataset.hash = newest.hash
  drawRunGraph(element.querySelector<SVGSVGElement>('.ui-row__graph')!, newest, context.geometry, context.graphWidth, focus)
  slot(element, 'label').textContent = `${rows.length} plain commits`
  slot(element, 'subjects').textContent = rows.map((row) => row.subject).join(' · ')
  people(slot(element, 'people'), rows)
  people(slot(element, 'people-sub'), rows)
  const ago = rowTime(newest.authorTime, context.now, context.dates, context.mode === 'wide' ? 'short' : 'long')
  slot(element, 'ago').textContent = ago
  slot(element, 'ago-sub').textContent = ago
  slot(element, 'hash').textContent = shortHash(newest.hash)
  slot(element, 'hash-sub').textContent = shortHash(newest.hash)
}

export function fillSepRow(element: HTMLElement, label: string, count: number, segments: LaneSegment[], focus: ReadonlySet<string> | null, context: RowContext): void {
  drawSepGraph(element.querySelector<SVGSVGElement>('.ui-row__graph')!, segments, context.geometry, context.graphWidth, focus)
  slot(element, 'label').textContent = label
  slot(element, 'count').textContent = String(count)
}
