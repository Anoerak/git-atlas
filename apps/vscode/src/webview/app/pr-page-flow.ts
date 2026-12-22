import type { PullPageData } from '../../core/pr/view/pull-data.ts'
import { request } from '../rpc.ts'
import { emptyPrPage, prKey } from '../state/pr-page-state.ts'
import type { DiffMode, PrTab } from '../state/pr-page-state.ts'
import { state, update } from '../state/store.ts'
import { findRow, selectPr, setPage } from './pr-flow.ts'

const FAILED = (message: string): PullPageData => ({ detail: null, conversation: null, detailError: message, conversationError: message })

const isOpen = (repo: string, number: number): boolean => state.prOpen?.repo === repo && state.prOpen.number === number

async function readPage(repo: string, number: number): Promise<void> {
  let data: PullPageData
  try {
    data = await request('prDetail', { repo, number, parts: 'both' })
  } catch (error) {
    data = FAILED(error instanceof Error ? error.message : String(error))
  }
  // The user may have gone to another page while GitHub answered.
  if (isOpen(repo, number)) update({ prPage: { ...state.prPage, data, loading: false } })
}

async function readPatches(repo: string, number: number): Promise<void> {
  update({ prPage: { ...state.prPage, patchesLoading: true } })
  let patches
  try {
    patches = await request('prPatches', { repo, number })
  } catch (error) {
    patches = { files: [], error: error instanceof Error ? error.message : String(error) }
  }
  if (!isOpen(repo, number)) return
  const file = state.prPage.file ?? defaultFile(patches.files.map((item) => item.path))
  update({ prPage: { ...state.prPage, patches, patchesLoading: false, file } })
}

// The file the Files tab opens on: the first one people commented on, since that is where the conversation is.
export function defaultFile(paths: readonly string[]): string | null {
  const commented = new Set((state.prPage.data?.conversation?.threads ?? []).map((thread) => thread.path))
  return paths.find((path) => commented.has(path)) ?? paths[0] ?? null
}

// The Files tab needs the diffs, which are a separate read; they are fetched the first time the tab is shown.
function needPatches(): void {
  const open = state.prOpen
  if (open?.tab === 'files' && state.prPage.patches === null && !state.prPage.patchesLoading) void readPatches(open.repo, open.number)
}

export function openPrPage(repo: string, number: number, tab: PrTab = 'conversation'): void {
  const same = isOpen(repo, number)
  update({
    page: 'prs',
    prOpen: { repo, number, tab },
    prPage: same ? state.prPage : { ...emptyPrPage(state.prPage.diff), loading: true },
  })
  if (!same) void readPage(repo, number)
  needPatches()
}

// From a row of the list, which is known by its id.
export function openRowPage(id: string): void {
  const row = findRow(id)
  if (row) openPrPage(row.repo, row.number)
}

export function closePrPage(): void {
  update({ prOpen: null, prPage: emptyPrPage(state.prPage.diff) })
}

// What GitHub says now: both reads again, the diffs only when the Files tab is open.
export function reloadPrPage(): void {
  const open = state.prOpen
  if (!open) return
  update({ prPage: { ...emptyPrPage(state.prPage.diff), loading: true, file: state.prPage.file } })
  void readPage(open.repo, open.number)
  needPatches()
}

export function setPrTab(tab: PrTab): void {
  if (!state.prOpen || state.prOpen.tab === tab) return
  update({ prOpen: { ...state.prOpen, tab } })
  needPatches()
}

export const selectPrFile = (file: string): void => update({ prPage: { ...state.prPage, file } })
export const setDiffMode = (diff: DiffMode): void => update({ prPage: { ...state.prPage, diff } })

// The row of the open page, when the list has it: checking out, the graph and Compare work from the row.
export function openRow(): ReturnType<typeof findRow> {
  const open = state.prOpen
  if (!open) return undefined
  const key = prKey(open.repo, open.number)
  return state.pr.pr.sections.flatMap((section) => section.rows).find((row) => prKey(row.repo, row.number) === key)
}

// Back to the list, with the pull request still selected there.
export function backToList(): void {
  const row = openRow()
  closePrPage()
  setPage('prs')
  if (row) selectPr(row.id)
}
