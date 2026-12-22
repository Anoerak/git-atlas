import * as vscode from 'vscode'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import type { PrefsStore } from './prefs-store.ts'

const isInside = (folder: string, file: string): boolean => file === folder || file.startsWith(`${folder}/`)

// Saved choice first, then the repository of the file being edited, then the first one open.
export function selectedRepoId(registry: RepoRegistry, prefs: PrefsStore): string | null {
  const saved = prefs.get().repo
  if (saved && registry.get(saved)) return saved
  const active = vscode.window.activeTextEditor?.document.uri.fsPath
  const owner = active ? registry.all().filter((repo) => isInside(repo.id, active)).sort((a, b) => b.id.length - a.id.length)[0] : undefined
  return owner?.id ?? registry.all()[0]?.id ?? null
}
