import * as vscode from 'vscode'
import type { PrStore } from './pr-store.ts'

const GITHUB_EXTENSION_ID = 'GitHub.vscode-pull-request-github'

export function openInBrowser(url: string): Thenable<boolean> {
  return vscode.env.openExternal(vscode.Uri.parse(url))
}

// The GitHub Pull Requests extension exposes no command that takes a pull request, because
// pr.openDescription expects its own tree node. Its URI handler is the way in. The handler finds the
// repository among the folders that are open, so it is only used for those; anything else opens in the browser.
export function canOpenInEditor(store: PrStore, repo: string): boolean {
  return store.findLocalRepo(repo) !== undefined && vscode.extensions.getExtension(GITHUB_EXTENSION_ID) !== undefined
}

export type EditorTarget = 'pull' | 'issue'

export async function openInEditor(store: PrStore, repo: string, number: number, target: EditorTarget): Promise<void> {
  // The extension matches the name its own remote has, which can be an old name of a renamed repository.
  const [owner, name] = (store.findLocalRepo(repo)?.remoteSlug ?? repo).split('/')
  const issue = target === 'issue'
  const uri = vscode.Uri.from({
    scheme: vscode.env.uriScheme,
    authority: GITHUB_EXTENSION_ID,
    path: issue ? '/open-issue-webview' : '/open-pull-request-webview',
    query: JSON.stringify(issue ? { owner, repo: name, issueNumber: number } : { owner, repo: name, pullRequestNumber: number }),
  })
  await vscode.env.openExternal(uri)
}

// Inside VS Code when the repository is open here and the GitHub extension is installed, otherwise on GitHub.
export async function openPullRequest(store: PrStore, repo: string, number: number, url: string): Promise<void> {
  if (canOpenInEditor(store, repo)) await openInEditor(store, repo, number, 'pull')
  else await openInBrowser(url)
}
