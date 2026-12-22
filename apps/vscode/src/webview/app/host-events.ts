import type { EventMessage } from '../../core/protocol/messages.ts'
import { state, update } from '../state/store.ts'
import { refreshAll, resetForRepo } from './loader.ts'
import { applyPrData, setPage } from './pr-flow.ts'
import { applySettings } from './settings.ts'
import { focusSearch } from './search.ts'
import { openTool } from './tools.ts'
import { setView } from './view.ts'

let staleWhileHidden = false

// Changes that arrive while the view is hidden are applied when it is shown again.
export function installVisibilityRefresh(): void {
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && staleWhileHidden) {
      staleWhileHidden = false
      void refreshAll()
    }
  })
}

export function onHostEvent(event: EventMessage): void {
  if (event.event === 'changed') {
    if (event.repo !== state.repo) return
    if (document.visibilityState === 'visible') void refreshAll()
    else staleWhileHidden = true
  } else if (event.event === 'repos') {
    update({ repos: event.repos })
    if (event.repo !== state.repo) {
      resetForRepo(event.repo)
      void refreshAll()
    }
  } else if (event.event === 'settings') applySettings(event.settings)
  else if (event.event === 'pr') applyPrData(event.data)
  else if (event.event === 'page') setPage(event.page)
  else if (event.event === 'dialog') openTool(event.dialog)
  else if (event.panel === 'search') {
    setView('graph')
    focusSearch()
  } else setView(event.panel)
}
