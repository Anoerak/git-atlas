import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { perform } from './perform.ts'

export async function openMoveDialog(branch: string, hash: string): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const dialog = { branch, hash, plan: null, error: null }
  update({ ...NO_DIALOGS, moveDialog: dialog })
  try {
    const plan = await request('movePlan', { repo, branch, hash })
    if (state.moveDialog === dialog) update({ moveDialog: { ...dialog, plan } })
  } catch (error) {
    if (state.moveDialog === dialog) update({ moveDialog: { ...dialog, error: error instanceof Error ? error.message : String(error) } })
  }
}

export function closeMoveDialog(): void {
  update({ moveDialog: null })
}

export async function confirmMove(): Promise<void> {
  const dialog = state.moveDialog
  if (!dialog) return
  closeMoveDialog()
  await perform({ kind: 'moveBranch', branch: dialog.branch, hash: dialog.hash })
}
