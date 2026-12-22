import { relate } from '../../core/graph/relation.ts'
import { WIP_HASH } from '../../core/model/graph.ts'
import { clearFocus } from '../app/focus.ts'
import { openMoveDialog } from '../app/move-flow.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { state } from '../state/store.ts'
import { clearFloating, placeFloating } from './floating.ts'
import { byId } from '../dom/template.ts'

const START_DISTANCE = 5
const GHOST_OFFSET = 10
const TIP_SELECTOR = '.ui-dragtip'

interface Drag {
  branch: string
  tip: string
  badge: HTMLElement
  x: number
  y: number
  started: boolean
  ghost: HTMLElement | null
  target: HTMLElement | null
}

let drag: Drag | null = null
let swallowClick = false

const noun = (count: number): string => `${count} ${count === 1 ? 'commit' : 'commits'}`

function hintFor(branch: string, tip: string, target: string): { title: string; text: string } | null {
  const relation = relate(state.graph?.rows ?? [], tip, target)
  if (relation?.kind === 'same') return null
  if (relation?.kind === 'forward') return { title: 'Fast-forward', text: `adds ${noun(relation.count)} · drop to confirm` }
  if (relation?.kind === 'back') return { title: 'Moves the branch back', text: `${noun(relation.count)} leave ${branch} · drop to confirm` }
  if (relation?.kind === 'diverged') return { title: 'Not a fast-forward', text: 'drop to see what changes' }
  return { title: `Move ${branch} here`, text: 'drop to see what changes' }
}

function setTarget(next: HTMLElement | null): void {
  if (drag?.target === next) return
  drag?.target?.classList.remove('is-drop')
  if (drag) drag.target = next
  next?.classList.add('is-drop')
}

function rowUnder(x: number, y: number): HTMLElement | null {
  const row = document.elementFromPoint(x, y)?.closest<HTMLElement>('.ui-row')
  const hash = row?.dataset.hash
  return row && hash && hash !== WIP_HASH && !row.classList.contains('ui-row--run') ? row : null
}

function showTip(x: number, y: number): void {
  clearFloating(TIP_SELECTOR)
  const current = drag
  const hash = current?.target?.dataset.hash
  if (!current || !hash) return
  const hint = hintFor(current.branch, current.tip, hash)
  if (!hint) {
    setTarget(null)
    return
  }
  const tip = cloneTemplate('t-drag-tip')
  slot(tip, 'title').textContent = hint.title
  slot(tip, 'text').textContent = hint.text
  placeFloating(tip, new DOMRect(x, y, 0, 0), x + GHOST_OFFSET)
}

function begin(current: Drag): void {
  current.started = true
  clearFocus()
  const ghost = current.badge.cloneNode(true) as HTMLElement
  ghost.classList.add('ui-ghost')
  byId('card-host').append(ghost)
  current.ghost = ghost
  document.body.classList.add('is-dragging')
}

function onMove(event: PointerEvent): void {
  if (!drag) return
  if (!drag.started && Math.hypot(event.clientX - drag.x, event.clientY - drag.y) < START_DISTANCE) return
  if (!drag.started) begin(drag)
  drag.ghost!.style.left = `${event.clientX + GHOST_OFFSET}px`
  drag.ghost!.style.top = `${event.clientY - GHOST_OFFSET}px`
  setTarget(rowUnder(event.clientX, event.clientY))
  showTip(event.clientX, event.clientY + GHOST_OFFSET)
}

function finish(drop: boolean): void {
  const current = drag
  if (!current) return
  drag = null
  document.removeEventListener('pointermove', onMove)
  document.removeEventListener('pointerup', onUp)
  document.removeEventListener('keydown', onKey, true)
  document.body.classList.remove('is-dragging')
  current.ghost?.remove()
  clearFloating(TIP_SELECTOR)
  current.target?.classList.remove('is-drop')
  if (!current.started) return
  swallowClick = true
  setTimeout(() => (swallowClick = false), 0)
  const hash = current.target?.dataset.hash
  if (drop && hash && hash !== current.tip) void openMoveDialog(current.branch, hash)
}

function onUp(): void {
  finish(true)
}

function onKey(event: KeyboardEvent): void {
  if (event.key !== 'Escape') return
  event.stopPropagation()
  finish(false)
}

// Local branch labels can be dragged onto a commit to move the branch there; a click without movement stays a click.
export function initGraphDrag(scroller: HTMLElement): void {
  scroller.addEventListener('pointerdown', (event) => {
    if (event.button !== 0 || drag) return
    const badge = (event.target as Element).closest<HTMLElement>('[data-badge]')
    const row = badge?.closest<HTMLElement>('.ui-row')
    const record = state.graph?.rows.find((item) => item.hash === row?.dataset.hash)
    const info = record?.badges[Number(badge?.dataset.badge)]
    if (!badge || !record || !info || (info.kind !== 'head' && info.kind !== 'local')) return
    drag = { branch: info.label, tip: record.hash, badge, x: event.clientX, y: event.clientY, started: false, ghost: null, target: null }
    document.addEventListener('pointermove', onMove)
    document.addEventListener('pointerup', onUp)
    document.addEventListener('keydown', onKey, true)
  })
  scroller.addEventListener(
    'click',
    (event) => {
      if (swallowClick) event.stopPropagation()
    },
    true,
  )
}
