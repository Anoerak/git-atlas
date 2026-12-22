import * as vscode from 'vscode'
import { isValidSlug } from '../../core/pr/repos/repo-set.ts'
import type { PrStore } from './pr-store.ts'
import { readPrSettings } from './settings-source.ts'

const SECTION = 'gitAtlas'

// Settings go to the workspace (the .code-workspace file in a multi-root window) when one is open.
function writeTarget(): vscode.ConfigurationTarget {
  return vscode.workspace.workspaceFolders ? vscode.ConfigurationTarget.Workspace : vscode.ConfigurationTarget.Global
}

function includesSlug(list: readonly string[], slug: string): boolean {
  return list.some((entry) => entry.toLowerCase() === slug.toLowerCase())
}

// A repository can be listed under several names after a rename, so all of them are removed.
async function removeFromRepos(names: readonly string[]): Promise<void> {
  const config = vscode.workspace.getConfiguration(SECTION)
  const inspected = config.inspect<string[]>('pullRequests.repos')
  const levels = [
    { target: vscode.ConfigurationTarget.Workspace, value: inspected?.workspaceValue },
    { target: vscode.ConfigurationTarget.Global, value: inspected?.globalValue },
  ]
  for (const { target, value } of levels) {
    const kept = value?.filter((entry) => !includesSlug(names, entry))
    if (value && kept && kept.length !== value.length) await config.update('pullRequests.repos', kept, target)
  }
}

async function addToExcluded(slug: string): Promise<void> {
  const excluded = readPrSettings().excludeRepos
  if (includesSlug(excluded, slug)) return
  await vscode.workspace.getConfiguration(SECTION).update('pullRequests.excludeRepos', [...excluded, slug], writeTarget())
}

// Asks for a repository as owner/name; the text of what happened comes back, or null when it was dismissed.
export async function addRepo(): Promise<string | null> {
  const input = await vscode.window.showInputBox({
    title: 'Add repository',
    prompt: 'Repository as owner/name',
    placeHolder: 'acme/my-repo',
    validateInput: (value) => (isValidSlug(value.trim()) ? undefined : 'Use the form owner/name'),
  })
  const slug = input?.trim()
  if (!slug) return null

  const current = readPrSettings().repos
  if (includesSlug(current, slug)) return `${slug} is already in the list.`
  await vscode.workspace.getConfiguration(SECTION).update('pullRequests.repos', [...current, slug], writeTarget())
  return null
}

// Added by hand, it leaves the list; found in the workspace, it goes to the excluded ones instead of being deleted.
export async function removeRepo(store: PrStore, slug: string): Promise<void> {
  const entry = store.repoSet.repos.find((candidate) => candidate.slug.toLowerCase() === slug.toLowerCase())
  if (!entry) return
  if (entry.origins.includes('explicit')) await removeFromRepos(entry.names)
  if (entry.origins.includes('detected')) await addToExcluded(entry.slug)
}

export async function detectRepos(store: PrStore): Promise<string> {
  if (!readPrSettings().autoDetect) await vscode.workspace.getConfiguration(SECTION).update('pullRequests.autoDetect', true, writeTarget())
  await store.refresh('manual')
  const found = store.repoSet.repos.filter((entry) => entry.origins.includes('detected')).length
  return found > 0 ? `Detected ${found} repositories from the workspace.` : 'No repositories were detected in the open repositories. See the Git Atlas output for the reason.'
}
