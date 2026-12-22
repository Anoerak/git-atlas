import { prAction, selectThread } from '../app/pr-flow.ts'
import { state } from '../state/store.ts'
import { showToast } from './toast.ts'

// GitHub stops notifying about the thread, and it leaves the list at once. There is no undo here: unmuting is done on GitHub.
export async function muteThread(id: string): Promise<void> {
  if (state.inboxSelected === id) selectThread(null)
  await prAction({ kind: 'mute', id })
}

// The thread leaves the list at once; GitHub is told after a few seconds, so there is time to undo.
export async function markDone(id: string): Promise<void> {
  if (state.inboxSelected === id) selectThread(null)
  if (!(await prAction({ kind: 'markDone', id }))) return
  showToast('Marked as done.', [{ label: 'Undo', run: () => void prAction({ kind: 'undoDone', id }) }])
}
