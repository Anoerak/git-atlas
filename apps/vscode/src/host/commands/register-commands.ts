import * as vscode from 'vscode'
import type { ToolName } from '../../core/menu/types.ts'
import type { AtlasAction } from '../../core/protocol/actions.ts'
import type { PanelName } from '../../core/protocol/messages.ts'
import { WALKTHROUGH_ID } from '../../core/walkthrough.ts'
import { runAction } from '../actions/run-action.ts'
import type { HostServices } from '../session/handle-request.ts'
import { handlePick } from '../session/pick-handlers.ts'
import { selectedRepoId } from '../session/selection.ts'
import type { SessionHub } from '../session/session-hub.ts'
import type { FullScreen } from '../ui/full-screen.ts'
import { TOGGLE_FULL_SCREEN } from '../ui/status-bar.ts'
import { VIEW_ID } from '../session/atlas-view.ts'
import type { AtlasPanel } from '../session/atlas-view.ts'
import type { RebasePanels } from '../session/rebase-panels.ts'

interface CommandDeps {
  services: HostServices
  hub: SessionHub
  panel: AtlasPanel
  rebases: RebasePanels
  fullScreen: FullScreen
}

async function runOnSelected({ services }: CommandDeps, title: string, action: AtlasAction): Promise<void> {
  const id = selectedRepoId(services.registry, services.prefs)
  if (!id) {
    void vscode.window.showInformationMessage('Git Atlas: no Git repository is open.')
    return
  }
  const result = await vscode.window.withProgress({ location: vscode.ProgressLocation.Window, title: `Git Atlas: ${title}` }, () => runAction({ repo: services.registry.require(id) }, action))
  if (!result.ok && result.message) void vscode.window.showErrorMessage(result.message)
}

async function showPanel(deps: CommandDeps, panel: PanelName): Promise<void> {
  await vscode.commands.executeCommand(`${VIEW_ID}.focus`)
  deps.hub.broadcast({ event: 'panel', panel })
}

async function showTool(deps: CommandDeps, dialog: ToolName): Promise<void> {
  await vscode.commands.executeCommand(`${VIEW_ID}.focus`)
  deps.hub.broadcast({ event: 'dialog', dialog })
}

async function selectRepository({ services, hub }: CommandDeps): Promise<void> {
  const id = await handlePick(services.registry, '', { kind: 'repo' })
  if (typeof id !== 'string') return
  await services.prefs.choose(id)
  hub.broadcast({ event: 'repos', repos: await services.registry.describe(), repo: id })
}

// From the palette: choose the commit or branch to rebase the current branch onto, then open the editor.
async function interactiveRebase({ services, rebases }: CommandDeps): Promise<void> {
  const id = selectedRepoId(services.registry, services.prefs)
  if (!id) {
    void vscode.window.showInformationMessage('Git Atlas: no Git repository is open.')
    return
  }
  const current = (await services.registry.require(id).git.probe(['symbolic-ref', '--short', '-q', 'HEAD']))?.trim() ?? null
  const onto = await handlePick(services.registry, id, { kind: 'ref', title: 'Interactive rebase: choose what to rebase onto', exclude: current })
  if (typeof onto === 'string' && onto !== '') await rebases.open(id, onto)
}

export function registerCommands(deps: CommandDeps): vscode.Disposable[] {
  const command = (id: string, handler: (...args: string[]) => unknown) => vscode.commands.registerCommand(`gitAtlas.${id}`, handler)
  return [
    command('focus', () => vscode.commands.executeCommand(`${VIEW_ID}.focus`)),
    command('openInEditor', () => deps.panel.open()),
    command('openWalkthrough', () => vscode.commands.executeCommand('workbench.action.openWalkthrough', WALKTHROUGH_ID, false)),
    vscode.commands.registerCommand(TOGGLE_FULL_SCREEN, () => deps.fullScreen.toggle()),
    command('refresh', () => {
      const id = selectedRepoId(deps.services.registry, deps.services.prefs)
      if (id) deps.hub.broadcast({ event: 'changed', repo: id })
    }),
    command('selectRepository', () => selectRepository(deps)),
    command('interactiveRebase', () => interactiveRebase(deps)),
    // Called by the pages, which know the repository and the base; not listed in the palette.
    command('openRebase', (repo: string, onto: string) => deps.rebases.open(repo, onto)),
    command('fetch', () => runOnSelected(deps, 'fetch', { kind: 'fetch' })),
    command('pull', () => runOnSelected(deps, 'pull', { kind: 'pull' })),
    command('push', () => runOnSelected(deps, 'push', { kind: 'push' })),
    command('undo', () => runOnSelected(deps, 'undo', { kind: 'undo' })),
    command('showReflog', () => showTool(deps, 'reflog')),
    command('branchHealth', () => showTool(deps, 'health')),
    command('showChanges', () => showPanel(deps, 'changes')),
    command('showCompare', () => showPanel(deps, 'compare')),
    command('searchCommits', () => showPanel(deps, 'search')),
  ]
}
