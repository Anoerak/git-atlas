import { countChanges } from '../../core/model/status.ts'
import { state } from '../state/store.ts'

// Marks the active view on every tab or button inside `root` and fills the changes counter.
export function syncViewTabs(root: ParentNode): void {
  for (const tab of root.querySelectorAll<HTMLElement>('[data-action="view"][data-view]')) {
    const active = tab.dataset.view === state.view
    tab.classList.toggle('is-active', active)
    tab.setAttribute('aria-selected', String(active))
  }
  const count = root.querySelector<HTMLElement>('[data-slot="changes-count"]')
  if (!count) return
  const total = state.status ? countChanges(state.status) : 0
  count.textContent = String(total)
  count.hidden = total === 0
}
