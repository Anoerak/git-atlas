import * as vscode from 'vscode'
import { OVERVIEW_OPTIONS, planImport } from '../../core/pr/import/overview-import.ts'
import type { Held, ImportStep } from '../../core/pr/import/overview-import.ts'
import type { OverviewNotice } from '../../core/pr/view/pr-data.ts'

export const OVERVIEW_EXTENSION_ID = 'local.pr-overview'

function held(section: string, name: string): Held {
  const inspected = vscode.workspace.getConfiguration(section).inspect<unknown>(name)
  return { global: inspected?.globalValue, workspace: inspected?.workspaceValue }
}

function plan(): ImportStep[] {
  const overview: Record<string, Held> = {}
  const atlas: Record<string, Held> = {}
  for (const [from, to] of OVERVIEW_OPTIONS) {
    overview[from] = held('prOverview', from)
    atlas[to] = held('gitAtlas', to)
  }
  return planImport(overview, atlas)
}

export function overviewNotice(): OverviewNotice {
  return { installed: vscode.extensions.getExtension(OVERVIEW_EXTENSION_ID) !== undefined, importable: plan().length > 0 }
}

const TARGETS = { global: vscode.ConfigurationTarget.Global, workspace: vscode.ConfigurationTarget.Workspace } as const

// Copies what PR Overview holds to the Git Atlas options. Nothing already set in Git Atlas is touched.
export async function importOverviewSettings(): Promise<number> {
  const steps = plan()
  const configuration = vscode.workspace.getConfiguration('gitAtlas')
  for (const step of steps) await configuration.update(step.option, step.value, TARGETS[step.level])
  return steps.length
}

// Opens the extension's page, where it can be disabled or uninstalled.
export function showOverviewExtension(): Thenable<unknown> {
  return vscode.commands.executeCommand('extension.open', OVERVIEW_EXTENSION_ID)
}
