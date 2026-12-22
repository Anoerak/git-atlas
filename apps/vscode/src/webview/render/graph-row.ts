import { prOfBadges } from '../app/branch-prs.ts'
import { shortName } from '../../core/format/name.ts'
import { absoluteTime, relativeTime, rowTime } from '../../core/format/time.ts'
import type { Geometry } from '../../core/graph/geometry.ts'
import { shortHash } from '../../core/model/commit.ts'
import type { GraphRow, WipSummary } from '../../core/model/graph.ts'
import type { DateStyle } from '../../core/model/settings.ts'
import { fillAvatar } from '../dom/avatar.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { cloneTemplate, setIcon, slot } from '../dom/template.ts'
import type { Mode } from '../state/app-state.ts'
import { createBadge } from './badge.ts'
import { createPrChip } from './pr-chip.ts'
import { drawRowGraph } from './graph-svg.ts'

export interface RowContext {
  geometry: Geometry
  graphWidth: number
  mode: Mode
  now: number
  dates: DateStyle
  // Lane keys of the focused branch, or null when nothing is focused.
  focus: ReadonlySet<string> | null
  pinned: ReadonlySet<string>
  // Open pull requests by branch name, for the chip next to a branch.
  prs: ReadonlyMap<string, PrRow>
}

export function createRow(): HTMLElement {
  return cloneTemplate('t-row')
}

export function wipSummary(wip: WipSummary): string {
  const parts = [
    wip.staged > 0 ? `${wip.staged} staged` : '',
    wip.changed > 0 ? `${wip.changed} changed` : '',
    wip.untracked > 0 ? `${wip.untracked} untracked` : '',
  ]
  return parts.filter(Boolean).join(' · ')
}

function fillBadges(element: HTMLElement, row: GraphRow, context: RowContext): void {
  const host = element.querySelector('.ui-row__badges')!
  const chipped = prOfBadges(row.badges, context.prs)
  const nodes = row.badges.flatMap((badge, index) => {
    const node = createBadge(badge, row.lane.color)
    node.dataset.badge = String(index)
    return [node]
  })
  // One chip per pull request, after the last branch badge of the row.
  const last = row.badges.findLastIndex((badge) => badge.kind !== 'tag' && badge.kind !== 'stash')
  if (chipped && last >= 0) nodes.splice(last + 1, 0, createPrChip(chipped))
  host.replaceChildren(...nodes)
  if (context.pinned.has(row.hash)) host.prepend(cloneTemplate('t-pin-mark'))
}

function fillText(element: HTMLElement, row: GraphRow, context: RowContext): void {
  const subject = element.querySelector<HTMLElement>('.ui-row__subject')!
  const meta = element.querySelector('.ui-row__meta')!
  const isWip = row.wip !== null
  subject.textContent = isWip ? 'Uncommitted changes' : row.subject
  subject.classList.toggle('ui-row__subject--wip', isWip)
  meta.textContent = row.wip ? wipSummary(row.wip) : ''
  const ago = isWip ? '' : rowTime(row.authorTime, context.now, context.dates, context.mode === 'wide' ? 'short' : 'long')
  const hash = isWip ? '' : shortHash(row.hash)
  const full = isWip ? '' : row.authorName
  const who = shortName(full)
  slot(element, 'who').textContent = who
  slot(element, 'ago').textContent = ago
  slot(element, 'hash').textContent = hash
  slot(element, 'who-sub').textContent = row.wip ? wipSummary(row.wip) : who
  slot(element, 'ago-sub').textContent = ago
  slot(element, 'hash-sub').textContent = hash
  fillAvatar(slot(element, 'avatar'), full, row.avatar)
  fillAvatar(slot(element, 'avatar-sub'), full, row.avatar)
  slot(element, 'who').parentElement!.title = full
  // The tooltip gives the date in the other style.
  slot(element, 'ago').title = isWip ? '' : context.dates === 'absolute' ? relativeTime(row.authorTime, context.now) : absoluteTime(row.authorTime)
}

// Draws only the lanes of a row again, for a change of focus; the badges stay where the pointer may be.
export function redrawRowGraph(element: HTMLElement, row: GraphRow, context: RowContext): void {
  drawRowGraph(element.querySelector<SVGSVGElement>('.ui-row__graph')!, row, context.geometry, context.graphWidth, context.focus)
}

export function fillRow(element: HTMLElement, row: GraphRow, context: RowContext): void {
  element.dataset.hash = row.hash
  drawRowGraph(element.querySelector<SVGSVGElement>('.ui-row__graph')!, row, context.geometry, context.graphWidth, context.focus)
  fillBadges(element, row, context)
  fillText(element, row, context)
}
