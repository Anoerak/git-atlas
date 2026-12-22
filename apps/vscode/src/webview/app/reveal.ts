import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { loadGraph, selectCommit } from './loader.ts'
import { showNotice } from './notices.ts'

const MARGIN = 20
const STEP = 50

// Selects a commit and loads the graph far enough down to contain it.
export async function revealCommit(hash: string): Promise<void> {
  const repo = state.repo
  if (!repo) return
  selectCommit(hash)
  if (state.graph?.rows.some((row) => row.hash === hash)) return
  const index = await request('locate', { repo, filter: state.prefs.filter, hash })
  if (index < 0) {
    showNotice('info', 'This commit is not in the graph with the current branch filter.')
    return
  }
  update({ limit: Math.max(state.limit, Math.ceil((index + 1 + MARGIN) / STEP) * STEP) })
  await loadGraph()
}
