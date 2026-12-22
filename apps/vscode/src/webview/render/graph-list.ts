import { graphWidth } from '../../core/graph/geometry.ts'
import type { ListRow } from '../../core/graph/list-rows.ts'
import type { GraphRow } from '../../core/model/graph.ts'
import { branchPrs } from '../app/branch-prs.ts'
import { focusLanes } from '../app/focus.ts'
import { geometryFor } from '../app/geometry.ts'
import { expandRun, indexOfHash, listRows } from '../app/list-model.ts'
import { selectCommit } from '../app/loader.ts'
import { runMenuCommand } from '../app/menu-commands.ts'
import { setView } from '../app/view.ts'
import { MORE_ROW_HEIGHT } from '../constants.ts'
import { byId, cloneTemplate, slot } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'
import { initGraphDrag } from './graph-drag.ts'
import { initGraphHover } from './graph-hover.ts'
import { openRowMenu } from './graph-menu.ts'
import { createRow, fillRow, redrawRowGraph } from './graph-row.ts'
import type { RowContext } from './graph-row.ts'
import { createRunRow, createSepRow, fillRunRow, fillSepRow } from './tree-rows.ts'
import { createVirtualList } from './virtual-list.ts'
import type { VirtualList } from './virtual-list.ts'

let list: VirtualList | null = null
let shown: ListRow[] = []
let pinnedSet: { source: unknown; set: ReadonlySet<string> } | null = null

const rows = (): GraphRow[] => state.graph?.rows ?? []

function pinned(): ReadonlySet<string> {
  if (pinnedSet?.source !== state.pins) pinnedSet = { source: state.pins, set: new Set(state.pins.map((pin) => pin.hash)) }
  return pinnedSet.set
}

// A commit is dimmed while another branch is focused and it is not one of that branch's commits.
function isDim(item: ListRow | undefined): boolean {
  const focus = state.focus
  if (!focus || !item) return false
  if (item.type === 'sep') return true
  return item.type === 'run' ? !item.rows.some((row) => focus.hashes.has(row.hash)) : !focus.hashes.has(item.row.wip ? '__wip__' : item.row.hash)
}

function rowContext(): RowContext {
  const geometry = geometryFor(state.mode)
  return {
    geometry,
    graphWidth: graphWidth(geometry, state.graph?.laneCount ?? 1),
    mode: state.mode,
    now: Date.now(),
    dates: state.dates,
    focus: focusLanes(),
    pinned: pinned(),
    prs: branchPrs(),
  }
}

function applyState(element: HTMLElement, index: number): void {
  const item = shown[index]
  if (item?.type !== 'commit') {
    element.classList.toggle('is-dim', isDim(item))
    return
  }
  const { row } = item
  element.classList.toggle('is-selected', row.hash === state.selected)
  element.classList.toggle('is-head', row.hash === state.graph?.headHash)
  element.classList.toggle('is-dim', isDim(item))
  element.setAttribute('aria-selected', String(row.hash === state.selected))
}

function fillItem(element: HTMLElement, index: number): void {
  const item = shown[index]
  if (!item) return
  const context = rowContext()
  element.dataset.index = String(index)
  if (item.type === 'commit') fillRow(element, item.row, context)
  else if (item.type === 'run') fillRunRow(element, item.rows, context.focus, context)
  else fillSepRow(element, item.label, item.count, item.segments, context.focus, context)
  applyState(element, index)
}

function createItem(index: number): HTMLElement {
  const type = shown[index]?.type
  return type === 'run' ? createRunRow() : type === 'sep' ? createSepRow() : createRow()
}

// Every rendered row is drawn again when the focus changes. The elements stay, so a badge under the pointer is not replaced.
export function redrawFocus(): void {
  list?.forEachRendered((element, index) => {
    const item = shown[index]
    if (item?.type === 'commit') {
      redrawRowGraph(element, item.row, rowContext())
      applyState(element, index)
    } else fillItem(element, index)
  })
}

export function selectRowAt(index: number): void {
  const item = shown[index]
  if (item?.type !== 'commit') return
  if (item.row.wip) {
    setView('changes')
    return
  }
  selectCommit(item.row.hash)
  list?.scrollToIndex(index)
}

function indexOfTarget(target: EventTarget | null): number {
  const element = (target as Element | null)?.closest<HTMLElement>('.ui-row, .ui-sep')
  return element?.dataset.index === undefined ? -1 : Number(element.dataset.index)
}

function moveSelection(step: number): void {
  const all = rows()
  const from = all.findIndex((row) => row.hash === state.selected)
  for (let index = from + step; index >= 0 && index < all.length; index += step) {
    if (all[index]!.wip) continue
    selectCommit(all[index]!.hash)
    return
  }
}

function footer(): { element: HTMLElement; sync: () => void } {
  const element = cloneTemplate('t-graph-more')
  const sync = () => {
    const graph = state.graph
    const count = rows().filter((row) => !row.wip).length
    element.hidden = !graph || count === 0
    element.style.top = `${shown.length * geometryFor(state.mode).rowHeight}px`
    // With runs folded the count of commits and the count of lines differ, and the line says by how much.
    const folded = shown.filter((item) => item.type === 'run').length
    const lines = shown.filter((item) => item.type === 'run' || (item.type === 'commit' && !item.row.wip)).length
    const detail = folded > 0 ? ` in ${lines} rows · ${folded} ${folded === 1 ? 'run' : 'runs'} collapsed` : ''
    slot(element, 'text').textContent = graph?.hasMore ? `Showing ${count} commits${detail} ·` : `${count} commits${detail}`
    const button = slot(element, 'button')
    button.hidden = !graph?.hasMore
    button.textContent = `Load ${state.settings.pageSize} more`
  }
  return { element, sync }
}

function syncEmpty(): void {
  const empty = byId('graph-empty')
  const title = !state.ready ? '' : !state.repo ? 'No Git repository open' : state.graph && state.graph.rows.length === 0 ? 'No commits yet' : ''
  empty.hidden = title === ''
  if (title === '') return
  const box = cloneTemplate('t-empty')
  slot(box, 'title').textContent = title
  slot(box, 'text').textContent = state.repo ? 'Commit something to see the graph.' : 'Open a folder that contains a Git repository.'
  empty.replaceChildren(box)
}

export function initGraph(): void {
  const scroller = byId('graph-scroll')
  const spacer = byId('graph-spacer')
  const app = byId('app')
  const more = footer()
  spacer.append(more.element)

  list = createVirtualList({
    scroller,
    spacer,
    rowHeight: () => geometryFor(state.mode).rowHeight,
    count: () => shown.length,
    footerHeight: () => (more.element.hidden ? 0 : MORE_ROW_HEIGHT),
    create: createItem,
    fill: fillItem,
  })

  const rebuild = () => {
    shown = listRows()
    app.style.setProperty('--ga-graph-width', `${graphWidth(geometryFor(state.mode), state.graph?.laneCount ?? 1)}px`)
    more.sync()
    list!.reset()
    syncEmpty()
  }
  // A selection can split a folded run, and then the list has to be built again.
  const follow = () => {
    if (listRows() !== shown) rebuild()
    else list!.forEachRendered(applyState)
    const index = indexOfHash(state.selected)
    if (index >= 0) list!.scrollToIndex(index)
  }
  watch(['graph', 'mode', 'avatarBase', 'dates', 'prefs', 'pins', 'expandedRuns', 'pr'], rebuild)
  watch(['ready', 'repo'], syncEmpty)
  watch(['selected', 'pendingCompare'], follow)
  watch(['focus'], redrawFocus)

  scroller.addEventListener('click', (event) => {
    const index = indexOfTarget(event.target)
    const item = shown[index]
    if (!item) return
    if (item.type === 'run') expandRun(item.id)
    else if (item.type === 'commit' && event.altKey && !item.row.wip) runMenuCommand({ type: 'select-compare', ref: item.row.hash })
    else selectRowAt(index)
  })
  scroller.addEventListener('contextmenu', (event) => void openRowMenu(event, shown[indexOfTarget(event.target)]))
  initGraphHover(scroller)
  initGraphDrag(scroller)
  scroller.addEventListener('keydown', (event) => {
    if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      moveSelection(event.key === 'ArrowDown' ? 1 : -1)
    }
  })
  rebuild()
}

export function selectRowByHash(hash: string): void {
  const index = indexOfHash(hash)
  if (index < 0) {
    selectCommit(hash)
    return
  }
  const item = shown[index]
  if (item?.type === 'commit') selectRowAt(index)
  else selectCommit(hash)
}
