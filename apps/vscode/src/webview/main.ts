import { initCards } from './app/cards.ts'
import { onHostEvent, installVisibilityRefresh } from './app/host-events.ts'
import { refreshAll } from './app/loader.ts'
import { watchMode } from './app/mode.ts'
import { applyPrData } from './app/pr-flow.ts'
import { installDirKeys } from './app/dirs.ts'
import { installShortcuts } from './app/shortcuts.ts'
import { registerActions } from './app/register-actions.ts'
import { initSettings } from './app/settings.ts'
import { installActionDelegate } from './dom/actions.ts'
import { installTooltips } from './dom/tooltip.ts'
import { initChanges } from './render/changes-panel.ts'
import { initCompare } from './render/compare-panel.ts'
import { initMenuDismissal } from './render/context-menu.ts'
import { initDetail } from './render/commit-detail.ts'
import { initDialogs } from './render/dialogs.ts'
import { initFocusBar } from './render/focus-bar.ts'
import { initGraph } from './render/graph-list.ts'
import { initNotice } from './render/notice.ts'
import { initPrPage } from './render/pr-page.ts'
import { initPrsPage } from './render/prs-page.ts'
import { initRefsNav } from './render/refs-nav.ts'
import { initSearchPanel } from './render/search-panel.ts'
import { initShell } from './render/shell.ts'
import { initSettingsPanel } from './render/settings-panel.ts'
import { initSideTabs } from './render/side-tabs.ts'
import { initToolbar } from './render/toolbar.ts'
import { initViewPopover } from './render/view-popover.ts'
import { listen, request } from './rpc.ts'
import { update } from './state/store.ts'
import { initPrDetail } from './app/pr-detail-flow.ts'

async function start(): Promise<void> {
  installActionDelegate()
  registerActions()
  installShortcuts()
  installDirKeys()
  installVisibilityRefresh()
  installTooltips()
  initMenuDismissal()
  initCards()
  initViewPopover()
  initFocusBar()
  initShell()
  initToolbar()
  initSideTabs()
  initNotice()
  initGraph()
  initSearchPanel()
  initRefsNav()
  initDetail()
  initChanges()
  initCompare()
  initDialogs()
  initSettingsPanel()
  initPrsPage()
  initPrPage()
  initPrDetail()
  watchMode()
  listen(onHostEvent)

  const init = await request('init', {})
  initSettings(init.settings)
  update({ repos: init.repos, repo: init.repo, prefs: init.prefs, ready: true })
  applyPrData(init.pr)
  if (init.repo) await refreshAll()
}

void start()
