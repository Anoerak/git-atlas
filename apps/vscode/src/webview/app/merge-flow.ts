import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { NO_DIALOGS } from './dialog-state.ts'
import { showNotice } from './notices.ts'
import { perform } from './perform.ts'

export async function openMergeDialog(target: string): Promise<void> {
  const repo = state.repo
  const into = state.refs?.head.name ?? state.graph?.headName ?? null
  if (!repo) return
  if (!into) {
    showNotice('error', 'Check out a branch before merging.')
    return
  }
  const dialog = { target, into, preview: null, error: null, mode: 'ff' as const }
  update({ ...NO_DIALOGS, mergeDialog: dialog })
  try {
    const preview = await request('mergePreview', { repo, base: 'HEAD', target })
    if (state.mergeDialog === dialog) update({ mergeDialog: { ...dialog, preview } })
  } catch (error) {
    if (state.mergeDialog === dialog) update({ mergeDialog: { ...dialog, error: error instanceof Error ? error.message : String(error) } })
  }
}

export function setMergeMode(mode: 'ff' | 'no-ff'): void {
  if (state.mergeDialog) update({ mergeDialog: { ...state.mergeDialog, mode } })
}

export function closeMergeDialog(): void {
  update({ mergeDialog: null })
}

export async function confirmMerge(): Promise<void> {
  const dialog = state.mergeDialog
  if (!dialog) return
  closeMergeDialog()
  await perform({ kind: 'merge', ref: dialog.target, mode: dialog.mode })
}
