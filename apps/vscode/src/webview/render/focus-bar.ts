import { watch, state } from '../state/store.ts'
import { byId, slot } from '../dom/template.ts'
import { WIP_HASH } from '../../core/model/graph.ts'

// While a branch is kept in focus, a line under the list says how much of the history it lights up.
function sync(): void {
  const bar = byId('focus-bar')
  const focus = state.focus
  bar.hidden = !focus?.kept
  if (!focus?.kept) return
  const lit = focus.hashes.has(WIP_HASH) ? focus.hashes.size - 1 : focus.hashes.size
  const total = (state.graph?.rows ?? []).filter((row) => !row.wip).length
  slot(bar, 'text').textContent = `Focused on ${focus.label} · ${lit} of ${total} commits at full strength ·`
}

export function initFocusBar(): void {
  watch(['focus', 'graph'], sync)
  sync()
}
