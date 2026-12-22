import { backToList, openRow, setDiffMode, setPrTab } from '../app/pr-page-flow.ts'
import { compareWithBase } from '../app/pr-graph.ts'
import { prAction } from '../app/pr-flow.ts'
import { onAction } from '../dom/actions.ts'
import { byId } from '../dom/template.ts'
import type { DiffMode, PrTab } from '../state/pr-page-state.ts'
import { state, watch } from '../state/store.ts'
import { renderChecksTab } from './pr-page-checks.ts'
import { renderConversation } from './pr-page-conversation.ts'
import { renderFilesTab } from './pr-page-files.ts'
import { renderBar, renderHead } from './pr-page-head.ts'
import { pageFacts } from './pr-page-facts.ts'

function render(): void {
  if (!state.prOpen || state.page === 'git') return
  renderBar()
  renderHead()
  const tab = state.prOpen.tab
  byId('prp-body').dataset.tab = tab
  if (tab === 'files') renderFilesTab()
  else if (tab === 'checks') renderChecksTab()
  else renderConversation()
}

// Links inside what people wrote open outside VS Code; the host only opens web addresses.
function interceptLinks(): void {
  byId('prp-body').addEventListener('click', (event) => {
    const link = (event.target as Element).closest<HTMLAnchorElement>('.ui-md a[href]')
    if (!link) return
    event.preventDefault()
    void prAction({ kind: 'browser', url: link.href })
  })
}

export function initPrPage(): void {
  onAction('prp-back', () => backToList())
  onAction('prp-tab', (element) => setPrTab(element.dataset.tab as PrTab))
  onAction('prp-diff-mode', (element) => setDiffMode(element.dataset.mode as DiffMode))
  onAction('prp-preview', () => {
    const row = openRow()
    if (row) void compareWithBase(row.id)
  })
  onAction('prp-file-github', () => {
    const url = pageFacts()?.url
    if (url) void prAction({ kind: 'browser', url: `${url}/files` })
  })
  onAction('prp-check-open', (element) => {
    if (element.dataset.url) void prAction({ kind: 'browser', url: element.dataset.url })
  })
  interceptLinks()
  byId('pr-page').addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !(event.target as Element).closest('input, textarea')) backToList()
  })
  watch(['prOpen', 'prPage', 'page', 'mode', 'pr', 'prefs', 'collapsedDirs', 'ready'], render)
  render()
}

