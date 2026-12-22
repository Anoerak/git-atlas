import * as vscode from 'vscode'
import type { SettingChange, SettingKey } from '../../core/model/settings.ts'
import { SETTING_KEYS, SETTING_LOCATIONS } from './setting-keys.ts'

// An option is written where it is already overridden: in the workspace when it has a value there, otherwise for the user.
function targetFor(inspected: ReturnType<vscode.WorkspaceConfiguration['inspect']>): vscode.ConfigurationTarget {
  return inspected?.workspaceValue !== undefined ? vscode.ConfigurationTarget.Workspace : vscode.ConfigurationTarget.Global
}

export async function writeSetting(change: SettingChange): Promise<void> {
  const { section, name } = SETTING_LOCATIONS[change.key]
  const configuration = vscode.workspace.getConfiguration(section)
  await configuration.update(name, change.value, targetFor(configuration.inspect(name)))
}

// Clears the values Git Atlas owns, for the user and for the workspace, so the defaults apply again.
export async function resetOwnedSettings(): Promise<void> {
  const owned = SETTING_KEYS.filter((key: SettingKey) => SETTING_LOCATIONS[key].owned)
  for (const key of owned) {
    const { section, name } = SETTING_LOCATIONS[key]
    const configuration = vscode.workspace.getConfiguration(section)
    for (const target of [vscode.ConfigurationTarget.Global, vscode.ConfigurationTarget.Workspace]) {
      // A workspace target fails when no folder is open; there is nothing to clear then.
      await Promise.resolve(configuration.update(name, undefined, target)).catch(() => undefined)
    }
  }
}
