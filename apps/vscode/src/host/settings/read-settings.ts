import * as vscode from 'vscode'
import type { AtlasSettings, SettingKey } from '../../core/model/settings.ts'
import { normalizeSettings } from '../../core/settings/normalize.ts'
import type { RawSettings } from '../../core/settings/normalize.ts'
import { SETTING_KEYS, SETTING_LOCATIONS } from './setting-keys.ts'

export function readSettings(): AtlasSettings {
  const raw: RawSettings = {}
  for (const key of SETTING_KEYS) {
    const { section, name } = SETTING_LOCATIONS[key]
    raw[key] = vscode.workspace.getConfiguration(section).get<unknown>(name)
  }
  return normalizeSettings(raw)
}

// True when a configuration change touched an option the panel shows.
export function affectsSettings(change: vscode.ConfigurationChangeEvent): boolean {
  return SETTING_KEYS.some((key: SettingKey) => change.affectsConfiguration(`${SETTING_LOCATIONS[key].section}.${SETTING_LOCATIONS[key].name}`))
}
