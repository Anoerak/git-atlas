import type { PullPageData } from '../../core/pr/view/pull-data.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { request } from '../rpc.ts'
import { prKey } from '../state/pr-page-state.ts'
import { state, update, watch } from '../state/store.ts'
import { findRow } from './pr-flow.ts'

const failed = (message: string): PullPageData => ({ detail: null, conversation: null, detailError: message, conversationError: null })

// The details panel reads again when the row was updated on GitHub, not on every push of the list.
const stamp = (row: PrRow): string => `${prKey(row.repo, row.number)}@${row.updatedAt}`

async function read(row: PrRow, key: string): Promise<void> {
  let data: PullPageData
  try {
    data = await request('prDetail', { repo: row.repo, number: row.number, parts: 'detail' })
  } catch (error) {
    data = failed(error instanceof Error ? error.message : String(error))
  }
  // Another row may have been selected while GitHub answered.
  if (state.prDetail?.key === key) update({ prDetail: { key, data, loading: false } })
}

function sync(): void {
  const row = state.page === 'prs' && state.prSelected !== null ? findRow(state.prSelected) : undefined
  if (!row) {
    if (state.prDetail !== null) update({ prDetail: null })
    return
  }
  const key = stamp(row)
  if (state.prDetail?.key === key) return
  update({ prDetail: { key, data: null, loading: true } })
  void read(row, key)
}

export function initPrDetail(): void {
  watch(['prSelected', 'pr', 'page'], sync)
  sync()
}
