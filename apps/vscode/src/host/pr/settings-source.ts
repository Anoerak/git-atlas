import * as vscode from 'vscode'
import { chooseHost } from '../../core/pr/github/endpoints.ts'
import type { Settings } from '../../core/pr/model/settings.ts'
import { toPrSettings } from '../../core/pr/view/settings-map.ts'
import { readSettings } from '../settings/read-settings.ts'

// The options of the pull request code, as they stand in VS Code right now.
export function readPrSettings(): Settings {
  return toPrSettings(readSettings())
}

export function readHost(settings: Settings): string {
  const enterpriseUri = vscode.workspace.getConfiguration('github-enterprise').get<string>('uri') ?? ''
  return chooseHost(settings.host, enterpriseUri)
}
