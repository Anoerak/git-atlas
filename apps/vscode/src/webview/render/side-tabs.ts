import { byId, cloneTemplate } from '../dom/template.ts'
import { watch } from '../state/store.ts'
import { syncViewTabs } from './view-tabs.ts'

// The wide layout switches the right panel here; the side bar layout uses the toolbar tabs.
export function initSideTabs(): void {
  const host = byId('side-tabs-host')
  host.append(cloneTemplate('t-side-tabs'))
  const sync = () => syncViewTabs(host)
  watch(['view', 'status'], sync)
  sync()
}
