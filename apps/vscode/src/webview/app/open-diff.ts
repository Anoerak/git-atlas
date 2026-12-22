import type { DiffContext } from '../../core/protocol/diff-context.ts'
import { request } from '../rpc.ts'
import { state } from '../state/store.ts'
import { showNotice } from './notices.ts'

export function openDiff(context: DiffContext): void {
  const repo = state.repo
  if (!repo) return
  request('openDiff', { repo, context }).catch((error: unknown) => showNotice('error', error instanceof Error ? error.message : String(error)))
}
