import { avatarBaseOf } from '../../core/model/settings.ts'
import type { AtlasSettings, SettingChange } from '../../core/model/settings.ts'
import { request } from '../rpc.ts'
import { state, update } from '../state/store.ts'
import { loadGraph } from './loader.ts'
import { showNotice } from './notices.ts'

function derived(settings: AtlasSettings) {
  return { settings, avatarBase: avatarBaseOf(settings), dates: settings.dates }
}

// The first settings of the page: nothing is loaded yet, so nothing is reloaded.
export function initSettings(settings: AtlasSettings): void {
  update({ ...derived(settings), limit: settings.pageSize })
}

// Settings that arrive while the page is open, from this panel or from VS Code's own settings editor.
export function applySettings(next: AtlasSettings): void {
  const pageChanged = next.pageSize !== state.settings.pageSize
  update({ ...derived(next), ...(pageChanged ? { limit: next.pageSize } : {}) })
  if (pageChanged) void loadGraph()
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

// Shows the change at once and writes it; when the write fails the real values come back.
export async function changeSetting(change: SettingChange): Promise<void> {
  applySettings({ ...state.settings, [change.key]: change.value })
  try {
    await request('setSetting', { change })
  } catch (error) {
    showNotice('error', `Could not save the setting: ${message(error)}`)
    applySettings(await request('settings', {}))
  }
}

export async function resetSettings(): Promise<void> {
  try {
    const prefs = await request('resetSettings', {})
    if (!prefs) return
    update({ prefs })
    applySettings(await request('settings', {}))
    void loadGraph()
  } catch (error) {
    showNotice('error', message(error))
  }
}

export async function chooseStartRepo(): Promise<void> {
  const picked = await request('pick', { repo: state.repo ?? '', request: { kind: 'startRepo' } })
  if (typeof picked !== 'string') return
  const repo = picked === '' ? null : picked
  await request('setStartRepo', { repo })
  update({ prefs: { ...state.prefs, startRepo: repo } })
}

export async function chooseCopilotModel(): Promise<void> {
  const picked = await request('pick', { repo: state.repo ?? '', request: { kind: 'copilotModel' } })
  if (typeof picked === 'string') await changeSetting({ key: 'copilotModel', value: picked })
}

export const openSettings = (): void => update({ settingsOpen: true })
export const closeSettings = (): void => update({ settingsOpen: false })
export const toggleSettings = (): void => update({ settingsOpen: !state.settingsOpen })
