import { hiddenColumns } from '../../core/model/settings.ts'
import { refsAreCollapsed } from '../app/refs-state.ts'
import { geometryFor } from '../app/geometry.ts'
import { byId } from '../dom/template.ts'
import { state, watch } from '../state/store.ts'

// The one place that reflects mode, view, the refs navigator, the settings panel and the table options onto the page, so CSS can pick the layout.
export function initShell(): void {
  const app = byId('app')
  const apply = () => {
    app.dataset.mode = state.mode
    app.dataset.page = state.page
    app.dataset.prpage = state.prOpen ? 'open' : 'closed'
    app.dataset.view = state.view
    app.dataset.refs = refsAreCollapsed() ? 'closed' : 'open'
    app.dataset.settings = state.settingsOpen ? 'open' : 'closed'
    app.dataset.dates = state.dates
    app.dataset.hide = hiddenColumns(state.settings.columns)
    app.style.setProperty('--ga-row-height', `${geometryFor(state.mode).rowHeight}px`)
  }
  watch(['mode', 'page', 'prOpen', 'view', 'prefs', 'width', 'settingsOpen', 'dates', 'settings'], apply)
  apply()
}
