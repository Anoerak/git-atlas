import type { NotificationView } from '../../core/pr/model/notification-view.ts'
import type { PrView } from '../../core/pr/model/pr-view.ts'
import type { PrAction, PrData } from '../../core/pr/view/pr-data.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import type { PrScope } from '../../core/pr/view/pr-scope.ts'
import { nextSort } from '../../core/pr/view/pr-sort.ts'
import type { PrSortKey } from '../../core/pr/view/pr-sort.ts'
import type { PageName } from '../../core/protocol/messages.ts'
import { request } from '../rpc.ts'
import { emptyPrPage } from '../state/pr-page-state.ts'
import { state, update } from '../state/store.ts'
import { showNotice } from './notices.ts'

// What the host sent about the pull requests and the inbox. A selection that no longer exists is dropped.
export function applyPrData(data: PrData): void {
  const rows = data.pr.sections.flatMap((section) => section.rows)
  const items = data.inbox.groups.flatMap((group) => group.items)
  update({
    pr: data,
    prSelected: state.prSelected !== null && rows.some((row) => row.id === state.prSelected) ? state.prSelected : null,
    inboxSelected: state.inboxSelected !== null && items.some((item) => item.id === state.inboxSelected) ? state.inboxSelected : null,
  })
}

// Another page, or the same one chosen again, leaves a pull request page for the list.
export function setPage(page: PageName): void {
  if (state.page !== page || state.prOpen) update({ page, prOpen: null, prPage: emptyPrPage(state.prPage.diff) })
}

// Runs an action of the pull request code. What went wrong, or what happened, shows in the notice.
export async function prAction(action: PrAction): Promise<boolean> {
  try {
    const result = await request('prRun', { action })
    if (result.message) showNotice(result.ok ? 'info' : 'error', result.message)
    return result.ok
  } catch (error) {
    showNotice('error', error instanceof Error ? error.message : String(error))
    return false
  }
}

export const changePrView = (change: Partial<PrView>): Promise<null> => request('setPrView', { change })
export const changeInboxView = (change: Partial<NotificationView>): Promise<null> => request('setInboxView', { change })

export const setScope = (prScope: PrScope): void => update({ prScope, prSelected: null })
export const setPrText = (prText: string): void => update({ prText })
export const sortBy = (key: PrSortKey): void => update({ prSort: nextSort(state.prSort, key) })
export const selectPr = (id: string | null): void => update({ prSelected: id })
export const selectThread = (id: string | null): void => update({ inboxSelected: id })

export function findRow(id: string): PrRow | undefined {
  for (const section of state.pr.pr.sections) {
    const row = section.rows.find((candidate) => candidate.id === id)
    if (row) return row
  }
  return undefined
}

export function openPr(row: PrRow, inBrowser: boolean): void {
  void prAction(inBrowser ? { kind: 'browser', url: row.url } : { kind: 'open', repo: row.repo, number: row.number, url: row.url })
}

export const openThread = (id: string): void => void prAction({ kind: 'openThread', id })

// A pull request chosen from elsewhere (the chip on a branch) is shown in the list, whatever the scope was.
export function showPr(id: string): void {
  update({ page: 'prs', prScope: 'all', prText: '', prSelected: id })
}
