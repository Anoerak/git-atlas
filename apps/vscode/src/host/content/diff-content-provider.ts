import * as vscode from 'vscode'
import type { DiffSide, DiffTarget } from '../../core/protocol/diff-context.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'

export const DIFF_SCHEME = 'git-atlas'

interface Query {
  repo: string
  kind: 'rev' | 'index' | 'empty'
  rev: string
}

const BINARY_NOTE = '(binary file)'

function sideUri(repo: string, side: DiffSide): vscode.Uri {
  if (side.kind === 'worktree') return vscode.Uri.file(`${repo}/${side.path}`)
  const query: Query = { repo, kind: side.kind, rev: side.kind === 'rev' ? side.rev : '' }
  return vscode.Uri.from({ scheme: DIFF_SCHEME, path: `/${side.path}`, query: JSON.stringify(query) })
}

export function openDiff(repo: string, target: DiffTarget): Thenable<unknown> {
  return vscode.commands.executeCommand('vscode.diff', sideUri(repo, target.left), sideUri(repo, target.right), target.title, { preview: true })
}

export class DiffContentProvider implements vscode.TextDocumentContentProvider {
  private readonly registry: RepoRegistry

  constructor(registry: RepoRegistry) {
    this.registry = registry
  }

  async provideTextDocumentContent(uri: vscode.Uri): Promise<string> {
    const query = JSON.parse(uri.query) as Query
    if (query.kind === 'empty') return ''
    const repo = this.registry.get(query.repo)
    if (!repo) return ''
    const path = uri.path.slice(1)
    try {
      const text = await repo.git.run(['show', `${query.kind === 'index' ? '' : query.rev}:${path}`])
      return text.includes('\0') ? BINARY_NOTE : text
    } catch {
      return ''
    }
  }
}
