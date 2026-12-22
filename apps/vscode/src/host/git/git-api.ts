import * as vscode from 'vscode'

// Hand-declared slice of the built-in git extension API; the extension ships no typings.
export interface ApiRepository {
  readonly rootUri: vscode.Uri
  readonly state: { readonly remotes: readonly ApiRemote[]; readonly onDidChange: vscode.Event<void> }
  fetch(options: { all?: boolean; prune?: boolean; silent?: boolean }): Promise<void>
  pull(unshallow?: boolean): Promise<void>
  push(remoteName?: string, branchName?: string, setUpstream?: boolean, force?: unknown): Promise<void>
}

export interface ApiRemote {
  readonly name: string
  readonly fetchUrl?: string
  readonly pushUrl?: string
}

export interface GitApi {
  readonly git: { readonly path: string }
  readonly repositories: ApiRepository[]
  readonly onDidOpenRepository: vscode.Event<ApiRepository>
  readonly onDidCloseRepository: vscode.Event<ApiRepository>
}

interface GitExtensionExports {
  getAPI(version: 1): GitApi
}

export async function loadGitApi(): Promise<GitApi | null> {
  const extension = vscode.extensions.getExtension<GitExtensionExports>('vscode.git')
  if (!extension) return null
  const exports = extension.isActive ? extension.exports : await extension.activate()
  return exports.getAPI(1)
}
