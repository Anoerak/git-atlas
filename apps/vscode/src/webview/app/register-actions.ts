import { clearFocus } from './focus.ts'
import type { CompareMode } from '../../core/model/compare.ts'
import type { SearchMode } from '../../core/model/search.ts'
import { onAction } from '../dom/actions.ts'
import { selectRowByHash } from '../render/graph-list.ts'
import { toggleSectionOf } from '../render/section.ts'
import { request } from '../rpc.ts'
import type { FileView } from '../../core/model/repo.ts'
import type { View } from '../state/app-state.ts'
import { state, update } from '../state/store.ts'
import { pickCompareSide, setCompareMode, swapCompare } from './compare-flow.ts'
import { copyText } from './copy.ts'
import { loadGraph, refreshAll, resetForRepo } from './loader.ts'
import { clearNotice } from './notices.ts'
import { perform } from './perform.ts'
import { editPinNote, setPinned } from './pins-flow.ts'
import { pickBranches, savePrefsPatch, toggleFilter, toggleRefs } from './prefs.ts'
import { revealCommit } from './reveal.ts'
import { closeSearch, pickAuthor, pickPath, setMode, toggleCase, toggleRegex, toggleSearch } from './search.ts'
import { closeSettings, resetSettings, toggleSettings } from './settings.ts'
import { showToolsMenu } from './tools-menu.ts'
import { registerPrActions } from './pr-actions-ui.ts'
import { setView } from './view.ts'

async function pickRepository(): Promise<void> {
  const picked = await request('pick', { repo: state.repo ?? '', request: { kind: 'repo' } })
  if (typeof picked !== 'string' || picked === state.repo) return
  await request('selectRepo', { repo: picked })
  resetForRepo(picked)
  await refreshAll()
}

function loadMore(): void {
  update({ limit: state.limit + state.settings.pageSize })
  void loadGraph()
}

export function registerActions(): void {
  registerPrActions()
  onAction('fetch', () => void perform({ kind: 'fetch' }))
  onAction('pull', () => void perform({ kind: 'pull' }))
  onAction('push', () => void perform({ kind: 'push' }))
  onAction('open-editor', () => void request('command', { name: 'openInEditor' }))
  onAction('tools-menu', (element) => showToolsMenu(element))
  onAction('toggle-settings', toggleSettings)
  onAction('close-settings', closeSettings)
  onAction('reset-settings', () => void resetSettings())
  onAction('open-vscode-settings', () => void request('command', { name: 'openSettings' }))
  onAction('full-screen', () => void request('command', { name: 'toggleFullScreen' }))
  onAction('open-walkthrough', () => void request('command', { name: 'openWalkthrough' }))
  onAction('refresh', () => void refreshAll())
  onAction('pick-repo', pickRepository)
  onAction('view', (element) => setView(element.dataset.view as View))
  onAction('toggle-search', toggleSearch)
  onAction('search-close', closeSearch)
  onAction('search-mode', (element) => setMode(element.dataset.mode as SearchMode))
  onAction('search-case', toggleCase)
  onAction('search-regex', toggleRegex)
  onAction('search-author', pickAuthor)
  onAction('search-path', pickPath)
  onAction('load-hit', (element) => {
    const hash = element.closest<HTMLElement>('.ui-hit')?.dataset.hash
    if (hash) void revealCommit(hash)
  })
  onAction('pick-branches', pickBranches)
  onAction('toggle-refs', toggleRefs)
  onAction('toggle-filter', (element) => toggleFilter(element.dataset.filter as 'remotes' | 'tags' | 'stashes'))
  onAction('toggle-section', (element) => update({ collapsed: toggleSectionOf(element) }))
  onAction('dismiss-notice', clearNotice)
  onAction('show-output', () => void request('showOutput', {}))
  onAction('op-continue', () => void perform({ kind: 'continueOperation' }))
  onAction('op-abort', () => void perform({ kind: 'abortOperation' }))
  onAction('op-skip', () => void perform({ kind: 'skipOperation' }))
  onAction('show-changes', () => setView('changes'))
  onAction('load-more', loadMore)
  onAction('file-view', (element) => savePrefsPatch({ fileView: element.dataset.mode as FileView }))
  onAction('copy-hash', () => {
    if (state.commit) void copyText(state.commit.detail.hash)
  })
  onAction('select-parent', (element) => {
    if (element.dataset.hash) selectRowByHash(element.dataset.hash)
  })
  onAction('clear-focus', clearFocus)
  onAction('pin-edit', () => {
    if (state.selected) void editPinNote(state.selected)
  })
  onAction('pin-remove', () => {
    if (state.selected) void setPinned(state.selected, false)
  })
  onAction('pick-compare', (element) => pickCompareSide(element.dataset.side as 'base' | 'target'))
  onAction('compare-swap', swapCompare)
  onAction('compare-mode', (element) => setCompareMode(element.dataset.mode as CompareMode))
}
