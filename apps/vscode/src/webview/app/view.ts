import type { View } from '../state/app-state.ts'
import { update } from '../state/store.ts'
import { ensureCompareDefaults } from './compare-flow.ts'

export function setView(view: View): void {
  update({ view })
  if (view === 'compare') ensureCompareDefaults()
}
