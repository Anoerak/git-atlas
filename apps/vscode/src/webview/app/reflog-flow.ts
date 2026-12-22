import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { perform } from './perform.ts'

export async function openReflogDialog(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const dialog = { data: null, error: null }
  update({ ...NO_DIALOGS, reflogDialog: dialog })
  try {
    const data = await request('reflog', { repo })
    if (state.reflogDialog === dialog) update({ reflogDialog: { data, error: null } })
  } catch (error) {
    if (state.reflogDialog === dialog) update({ reflogDialog: { data: null, error: error instanceof Error ? error.message : String(error) } })
  }
}

export function closeReflogDialog(): void {
  update({ reflogDialog: null })
}

// The dialog closes first: the host asks its own question over the editor, and the graph refreshes behind it.
export function undoFromDialog(): void {
  closeReflogDialog()
  void perform({ kind: 'undo' })
}

export function restoreEntry(index: number): void {
  const entry = state.reflogDialog?.data?.entries[index]
  if (!entry) return
  closeReflogDialog()
  void perform({ kind: 'restore', hash: entry.hash })
}

export function branchFromEntry(index: number): void {
  const entry = state.reflogDialog?.data?.entries[index]
  if (!entry) return
  closeReflogDialog()
  void perform({ kind: 'createBranch', from: entry.hash })
}
