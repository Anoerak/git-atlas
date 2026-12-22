import { planSteps } from '../../core/rebase/groups.ts'
import { moveRow } from '../../core/rebase/plan.ts'
import { stopText } from '../../core/rebase/text.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { request } from '../rpc.ts'
import { moveTo } from './edit.ts'
import { ROW_HEIGHT } from './lane.ts'
import { closePicker } from './picker.ts'
import { rb } from './store.ts'

const MOVE_THRESHOLD = 4
const TIP_DELAY_MS = 220
const TIP_GAP = 8
const SCROLL_EDGE = 36
const SCROLL_STEP = 14

interface Drag {
  hash: string
  startX: number
  startY: number
  active: boolean
  row: HTMLElement
  ghost: HTMLElement | null
  line: HTMLElement | null
  tip: HTMLElement | null
  index: number
  timer: number | undefined
  latest: number
}

let drag: Drag | null = null
let dropped = false

// The click that follows a drag must not select the row it ended on.
export function wasDropped(): boolean {
  return dropped
}

export const isDragging = (): boolean => drag?.active === true

function rowsHost(): HTMLElement {
  return byId('rb-rows')
}

function cleanup(): void {
  if (!drag) return
  window.clearTimeout(drag.timer)
  drag.ghost?.remove()
  drag.line?.remove()
  drag.tip?.remove()
  drag.row.classList.remove('is-placeholder')
  document.body.classList.remove('is-dragging-row')
  drag = null
  document.removeEventListener('pointermove', onMove)
  document.removeEventListener('pointerup', onUp)
}

export function cancelDrag(): void {
  cleanup()
}

function begin(state: Drag): void {
  state.active = true
  closePicker()
  window.getSelection()?.removeAllRanges()
  document.body.classList.add('is-dragging-row')
  state.row.classList.add('is-placeholder')
  state.ghost = state.row.cloneNode(true) as HTMLElement
  state.ghost.classList.add('ui-rb-ghost')
  state.ghost.style.width = `${state.row.offsetWidth - 20}px`
  state.line = Object.assign(document.createElement('div'), { className: 'ui-rb-dropline' })
  rowsHost().append(state.ghost, state.line)
}

const beforeOf = (index: number): string | null => rb.plan?.order[index] ?? null

// A drop next to the row itself changes nothing.
function isNoop(state: Drag): boolean {
  const from = rb.plan?.order.indexOf(state.hash) ?? -1
  return state.index === from || state.index === from + 1
}

async function showTip(state: Drag): Promise<void> {
  const { plan, source, index: commits } = rb
  if (!plan || !source || isNoop(state)) return
  const before = beforeOf(state.index)
  const next = moveRow(plan, state.hash, before)
  const tip = state.tip ?? cloneTemplate('t-rb-tip')
  state.tip = tip
  slot(tip, 'title').textContent = before ? `Move before ${commits.get(before)?.subject ?? ''}` : `Move to the bottom, on top of ${source.label}`
  slot(tip, 'detail').textContent = 'Checking for conflicts'
  tip.style.top = `${(state.index + 1) * ROW_HEIGHT + TIP_GAP}px`
  if (!tip.isConnected) rowsHost().append(tip)
  const mine = ++state.latest
  const steps = planSteps(next, commits)
  const stop = await request('rebaseCheck', { repo: rb.repo, onto: source.base.hash, steps }).then((check) => stopText(check, steps, commits) ?? 'No conflicts expected').catch(() => '')
  if (drag === state && mine === state.latest) slot(tip, 'detail').textContent = stop
}

function onMove(event: PointerEvent): void {
  const state = drag
  if (!state) return
  if (!state.active) {
    if (Math.hypot(event.clientX - state.startX, event.clientY - state.startY) < MOVE_THRESHOLD) return
    begin(state)
  }
  const host = rowsHost()
  const rect = host.getBoundingClientRect()
  if (event.clientY < rect.top + SCROLL_EDGE) host.scrollTop -= SCROLL_STEP
  else if (event.clientY > rect.bottom - SCROLL_EDGE) host.scrollTop += SCROLL_STEP
  const y = event.clientY - rect.top + host.scrollTop
  const count = rb.plan?.order.length ?? 0
  const index = Math.max(0, Math.min(count, Math.round(y / ROW_HEIGHT)))
  state.ghost!.style.top = `${y - ROW_HEIGHT / 2}px`
  state.line!.style.top = `${index * ROW_HEIGHT}px`
  if (index !== state.index) {
    state.index = index
    state.tip?.remove()
    state.tip = null
    window.clearTimeout(state.timer)
    state.timer = window.setTimeout(() => void showTip(state), TIP_DELAY_MS)
  }
}

function onUp(): void {
  const state = drag
  if (!state) return
  const move = state.active && !isNoop(state)
  if (state.active) {
    dropped = true
    window.setTimeout(() => (dropped = false), 0)
  }
  const { hash, index } = state
  cleanup()
  if (move) moveTo(hash, beforeOf(index))
}

function onDown(event: PointerEvent): void {
  if (event.button !== 0 || (event.target as Element).closest('button, input, textarea, a')) return
  const row = (event.target as Element).closest<HTMLElement>('.ui-rb-row')
  const hash = row?.dataset.hash
  if (!row || !hash || row.classList.contains('is-locked') || rb.plan?.actions[hash] === undefined) return
  cleanup()
  drag = { hash, startX: event.clientX, startY: event.clientY, active: false, row, ghost: null, line: null, tip: null, index: -1, timer: undefined, latest: 0 }
  document.addEventListener('pointermove', onMove)
  document.addEventListener('pointerup', onUp)
}

export function installDrag(): void {
  rowsHost().addEventListener('pointerdown', onDown)
}
