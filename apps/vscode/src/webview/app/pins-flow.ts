import { WIP_HASH } from '../../core/model/graph.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { showNotice } from './notices.ts'

export const isPinned = (hash: string): boolean => state.pins.some((pin) => pin.hash === hash)

export async function loadPins(): Promise<void> {
  const repo = state.repo
  if (!repo) return
  try {
    const pins = await request('pins', { repo })
    if (state.repo === repo) update({ pins })
  } catch (error) {
    showNotice('error', error instanceof Error ? error.message : String(error))
  }
}

function subjectOf(hash: string): string {
  return state.graph?.rows.find((row) => row.hash === hash)?.subject ?? (state.commit?.detail.hash === hash ? state.commit.detail.subject : '')
}

async function save(hash: string, note: string | null): Promise<void> {
  const repo = state.repo
  if (!repo) return
  const pins = await request('setPin', { repo, hash, subject: subjectOf(hash), note })
  if (state.repo === repo) update({ pins })
}

async function askNote(value: string): Promise<string | null> {
  const repo = state.repo
  if (!repo) return null
  const answer = await request('pick', { repo, request: { kind: 'text', prompt: 'Note for this pin (optional)', value, placeHolder: 'Why did you pin it?' } })
  return typeof answer === 'string' ? answer : null
}

// Pins a commit after asking for a note, or unpins it. Dismissing the box leaves everything as it was.
export async function setPinned(hash: string, pinned: boolean): Promise<void> {
  if (hash === WIP_HASH) return
  if (!pinned) {
    await save(hash, null)
    return
  }
  const note = await askNote('')
  if (note !== null) await save(hash, note)
}

export async function editPinNote(hash: string): Promise<void> {
  const note = await askNote(state.pins.find((pin) => pin.hash === hash)?.note ?? '')
  if (note !== null) await save(hash, note)
}

export function togglePin(hash: string): void {
  void setPinned(hash, !isPinned(hash))
}
