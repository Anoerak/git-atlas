import type { AtlasAction } from '../../core/protocol/actions.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { refreshAll } from './loader.ts'
import { showNotice } from './notices.ts'

const LOCAL_ONLY = new Set<AtlasAction['kind']>(['copy', 'openFile', 'openUrl', 'openMarkdown'])

// Runs a git action in the host, reports the outcome and reloads what it may have changed.
export async function perform(action: AtlasAction): Promise<boolean> {
  const repo = state.repo
  if (!repo) return false
  update({ busy: true })
  try {
    const result = await request('run', { repo, action })
    if (result.message) showNotice(result.ok ? 'info' : 'error', result.message, result.output)
    if (!LOCAL_ONLY.has(action.kind)) await refreshAll()
    return result.ok
  } catch (error) {
    showNotice('error', error instanceof Error ? error.message : String(error))
    return false
  } finally {
    update({ busy: false })
  }
}
