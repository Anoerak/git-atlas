import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { copyText } from './copy.ts'
import { openPickDialog } from './pick-flow.ts'
import { showNotice } from './notices.ts'

export async function openWhereDialog(hash: string): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const dialog = { hash, data: null, error: null }
  update({ ...NO_DIALOGS, whereDialog: dialog })
  try {
    const data = await request('where', { repo, hash })
    if (state.whereDialog === dialog) update({ whereDialog: { ...dialog, data } })
  } catch (error) {
    if (state.whereDialog === dialog) update({ whereDialog: { ...dialog, error: error instanceof Error ? error.message : String(error) } })
  }
}

export function closeWhereDialog(): void {
  update({ whereDialog: null })
}

export function copyWhere(): void {
  const text = state.whereDialog?.data?.text
  if (text) void copyText(text)
}

// Asks for a local branch, then opens the cherry-pick dialog for it.
export async function pickBranchFromWhere(): Promise<void> {
  const repo = state.repo
  const hash = state.whereDialog?.hash
  if (!repo || !hash) return
  const answer = await request('pick', { repo, request: { kind: 'ref', title: 'Cherry-pick onto which branch?', exclude: null } })
  const name = typeof answer === 'string' ? answer : null
  if (!name) return
  if (!state.refs?.branches.some((branch) => branch.name === name)) {
    showNotice('info', 'Choose a local branch. A commit can only be put on a branch that lives on this computer.')
    return
  }
  void openPickDialog(hash, name)
}
