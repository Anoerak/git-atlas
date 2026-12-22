import * as vscode from 'vscode'
import { runAction } from '../actions/run-action.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import type { PrStore } from './pr-store.ts'

// Fetches the branch of a pull request and checks it out in the repository that is open here.
// Its result is the text of the problem, or null when it worked.
export async function checkoutPullRequest(store: PrStore, registry: RepoRegistry, repo: string, branch: string, isFork: boolean): Promise<string | null> {
  if (!vscode.workspace.isTrusted) return 'Checking out a branch is disabled in untrusted workspaces.'
  const local = store.findLocalRepo(repo)
  const managed = local ? registry.get(local.repoId) : undefined
  if (!local || !managed) return `${repo} is not open in this workspace.`
  if (isFork) return 'This pull request comes from a fork. Check it out with the GitHub Pull Requests extension.'

  try {
    return await vscode.window.withProgress({ location: vscode.ProgressLocation.Notification, title: `Checking out ${branch}` }, async () => {
      await managed.git.run(['fetch', local.remote, branch])
      const result = await runAction({ repo: managed }, { kind: 'checkout', ref: `${local.remote}/${branch}`, refKind: 'remote' })
      return result.ok ? null : (result.message ?? `Could not check out ${branch}.`)
    })
  } catch (error) {
    return `Could not check out ${branch}: ${error instanceof Error ? error.message : String(error)}`
  }
}
