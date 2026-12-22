import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import type { PickDialogState } from '../state/app-state.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { perform } from './perform.ts'

export async function openPickDialog(hash: string, target: string): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const dialog: PickDialogState = { hash, target, plan: null, error: null, checkout: false, record: true }
  update({ ...NO_DIALOGS, pickDialog: dialog })
  try {
    const plan = await request('pickPlan', { repo, hash, target })
    if (state.pickDialog?.hash === hash) update({ pickDialog: { ...state.pickDialog, plan } })
  } catch (error) {
    if (state.pickDialog?.hash === hash) update({ pickDialog: { ...state.pickDialog, error: error instanceof Error ? error.message : String(error) } })
  }
}

export function closePickDialog(): void {
  update({ pickDialog: null })
}

export function setPickOption(change: Partial<Pick<PickDialogState, 'checkout' | 'record'>>): void {
  if (state.pickDialog) update({ pickDialog: { ...state.pickDialog, ...change } })
}

export async function confirmPick(): Promise<void> {
  const dialog = state.pickDialog
  if (!dialog) return
  closePickDialog()
  await perform({ kind: 'pickOnto', hash: dialog.hash, target: dialog.target, record: dialog.record, checkout: dialog.checkout })
}

// A conflict is resolved on the branch itself: check it out, then the normal cherry-pick takes over.
export async function checkoutTarget(): Promise<void> {
  const dialog = state.pickDialog
  if (!dialog) return
  closePickDialog()
  await perform({ kind: 'checkout', ref: dialog.target, refKind: 'branch' })
}
