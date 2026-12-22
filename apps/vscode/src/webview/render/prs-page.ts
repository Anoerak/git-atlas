import { state, watch } from '../state/store.ts'
import { initFacets } from './prs-facets.ts'
import { initBar, syncBar } from './prs-bar.ts'
import { renderInspector } from './prs-inspector.ts'
import { initList, renderList } from './prs-list.ts'
import { renderNav } from './prs-nav.ts'
import { renderStatus } from './prs-status.ts'
import { initModeSwitch } from './mode-switch.ts'

function render(): void {
  // The Git page has its own screens; these are only kept up to date while one of the two pages is shown.
  if (state.page === 'git') return
  syncBar()
  renderNav()
  renderStatus()
  renderList()
  renderInspector()
}

export function initPrsPage(): void {
  initModeSwitch()
  initFacets()
  initBar()
  initList()
  watch(['pr', 'page', 'mode', 'prScope', 'prText', 'prSort', 'prSelected', 'inboxSelected', 'prDetail', 'prefs', 'collapsedDirs', 'ready'], render)
  render()
}
