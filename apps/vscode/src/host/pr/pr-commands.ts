import * as vscode from 'vscode'
import type { PageName } from '../../core/protocol/messages.ts'
import { VIEW_ID } from '../session/atlas-view.ts'
import type { SessionHub } from '../session/session-hub.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { showOutput } from '../ui/output-log.ts'
import { runPrAction } from './pr-actions.ts'
import type { PullRequests } from './pull-requests.ts'

async function show(hub: SessionHub, page: PageName): Promise<void> {
  await vscode.commands.executeCommand(`${VIEW_ID}.focus`)
  hub.broadcast({ event: 'page', page })
}

async function say(result: Awaited<ReturnType<typeof runPrAction>>): Promise<void> {
  if (!result.message) return
  if (result.ok) void vscode.window.showInformationMessage(result.message)
  else void vscode.window.showErrorMessage(result.message)
}

// The commands of the palette. The pages call the same actions through the `prRun` request.
export function registerPrCommands(pull: PullRequests, registry: RepoRegistry, hub: SessionHub): vscode.Disposable[] {
  const run = (action: Parameters<typeof runPrAction>[2]) => runPrAction(pull, registry, action).then(say)
  const command = (id: string, handler: () => unknown) => vscode.commands.registerCommand(`gitAtlas.${id}`, handler)
  return [
    command('showPullRequests', () => show(hub, 'prs')),
    command('showInbox', () => show(hub, 'inbox')),
    command('refreshPullRequests', () => vscode.window.withProgress({ location: vscode.ProgressLocation.Window, title: 'Git Atlas: pull requests' }, () => runPrAction(pull, registry, { kind: 'refresh' }))),
    command('signIn', () => run({ kind: 'signIn' })),
    command('signInAgain', () => run({ kind: 'signInAgain' })),
    command('addPullRequestRepository', () => run({ kind: 'addRepo' })),
    command('detectPullRequestRepositories', () => run({ kind: 'detectRepos' })),
    command('showOutput', () => showOutput()),
  ]
}
