import * as vscode from 'vscode'
import { resolveDiff } from '../../core/protocol/resolve-diff.ts'
import type { InitData, RequestMessage, RequestMap, RequestType } from '../../core/protocol/messages.ts'
import { runAction } from '../actions/run-action.ts'
import { generateCommitMessage } from '../copilot/generate-message.ts'
import { openDiff } from '../content/diff-content-provider.ts'
import { readBranchCard } from '../git/read-branch-card.ts'
import { readCommit } from '../git/read-commit.ts'
import { readCommitCard } from '../git/read-card.ts'
import { readCompare } from '../git/read-compare.ts'
import { locateCommit } from '../git/locate-commit.ts'
import { readGraph } from '../git/read-graph.ts'
import { readMergePreview } from '../git/read-merge-preview.ts'
import { readMovePlan } from '../git/read-move-plan.ts'
import { readPickPlan } from '../git/read-pick-plan.ts'
import { checkRebase } from '../git/check-rebase.ts'
import { readRebaseSource } from '../git/read-rebase-source.ts'
import { readWhere } from '../git/read-where.ts'
import { readNotes } from '../git/read-notes.ts'
import { readRefs } from '../git/read-refs.ts'
import { readHealth } from '../git/read-health.ts'
import { readReflog } from '../git/read-reflog.ts'
import { readSearch } from '../git/read-search.ts'
import { readStatus } from '../git/read-status.ts'
import { sanitizeChange } from '../../core/settings/normalize.ts'
import { readSettings } from '../settings/read-settings.ts'
import { resetOwnedSettings, writeSetting } from '../settings/write-setting.ts'
import { showOutput } from '../ui/output-log.ts'
import { confirm } from '../ui/prompts.ts'
import { runPrAction } from '../pr/pr-actions.ts'
import type { PullRequests } from '../pr/pull-requests.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { handlePick } from './pick-handlers.ts'
import type { PinsStore } from './pins-store.ts'
import type { PrefsStore } from './prefs-store.ts'
import { selectedRepoId } from './selection.ts'

export interface HostServices {
  registry: RepoRegistry
  prefs: PrefsStore
  pins: PinsStore
  pull: PullRequests
}

// What the page that sent a request lets the host do for it.
export interface PageContext {
  close?: () => void
}

const COMMANDS = {
  openInEditor: 'gitAtlas.openInEditor',
  toggleFullScreen: 'gitAtlas.toggleFullScreen',
  openWalkthrough: 'gitAtlas.openWalkthrough',
}

async function initialData({ registry, prefs, pull }: HostServices): Promise<InitData> {
  await prefs.applyStart((id) => registry.get(id) !== undefined)
  return { repos: await registry.describe(), repo: selectedRepoId(registry, prefs), prefs: prefs.get(), settings: readSettings(), pr: pull.data() }
}

export async function handleRequest(services: HostServices, message: RequestMessage, page: PageContext = {}): Promise<RequestMap[RequestType]['result']> {
  const { registry, prefs, pins, pull } = services
  switch (message.type) {
    case 'init':
      return initialData(services)
    case 'selectRepo':
      await prefs.choose(message.params.repo)
      return null
    case 'showOutput':
      showOutput()
      return null
    case 'savePrefs':
      await prefs.setView(message.params.prefs)
      return null
    case 'setStartRepo':
      await prefs.setStart(message.params.repo)
      return null
    case 'settings':
      return readSettings()
    case 'setSetting':
      await writeSetting(sanitizeChange(message.params.change))
      return null
    case 'resetSettings':
      if (!(await confirm('Reset the Git Atlas options?', 'Reset', 'Every Git Atlas option goes back to its default. The Pull and fetch options belong to Source Control and stay as they are.'))) return null
      await resetOwnedSettings()
      return prefs.reset()
    case 'graph':
      return readGraph(registry.require(message.params.repo).git, message.params.filter, message.params.limit)
    case 'refs':
      return readRefs(registry.require(message.params.repo).git)
    case 'status':
      return readStatus(registry.require(message.params.repo).git)
    case 'commit':
      return readCommit(registry.require(message.params.repo).git, message.params.hash)
    case 'compare':
      return readCompare(registry.require(message.params.repo).git, message.params.base, message.params.target, message.params.mode)
    case 'commitCard':
      return readCommitCard(registry.require(message.params.repo).git, message.params.hash)
    case 'branchCard':
      return readBranchCard(registry.require(message.params.repo).git, message.params.name)
    case 'where':
      return readWhere(registry.require(message.params.repo).git, message.params.hash)
    case 'pickPlan':
      return readPickPlan(registry.require(message.params.repo).git, message.params.hash, message.params.target)
    case 'movePlan':
      return readMovePlan(registry.require(message.params.repo).git, message.params.branch, message.params.hash)
    case 'rebaseSource': {
      const { rebaseAutostash, rebaseBackup, allowForcePush } = readSettings()
      const source = await readRebaseSource(registry.require(message.params.repo).git, message.params.onto, { autostash: rebaseAutostash, backup: rebaseBackup, forcePushAllowed: allowForcePush })
      return { ...source, fileView: prefs.get().fileView }
    }
    case 'rebaseCheck':
      return checkRebase(registry.require(message.params.repo).git, message.params.onto, message.params.steps)
    case 'openRebase':
      await vscode.commands.executeCommand('gitAtlas.openRebase', message.params.repo, message.params.onto)
      return null
    case 'closePage':
      if (message.params.message && message.params.level === 'warning') void vscode.window.showWarningMessage(message.params.message)
      else if (message.params.message) void vscode.window.showInformationMessage(message.params.message)
      page.close?.()
      return null
    case 'pins':
      return pins.get(message.params.repo)
    case 'setPin':
      return pins.set(message.params.repo, message.params.hash, message.params.subject, message.params.note)
    case 'search':
      return readSearch(registry.require(message.params.repo).git, message.params.query)
    case 'locate':
      return locateCommit(registry.require(message.params.repo).git, message.params.filter, message.params.hash)
    case 'mergePreview':
      return readMergePreview(registry.require(message.params.repo).git, message.params.base, message.params.target)
    case 'releaseNotes':
      return readNotes(registry.require(message.params.repo).git, message.params.from, message.params.to)
    case 'reflog':
      return readReflog(registry.require(message.params.repo).git)
    case 'health':
      return readHealth(registry.require(message.params.repo).git, message.params.base)
    case 'commitMessage':
      return generateCommitMessage(registry.require(message.params.repo).git, message.params.amend)
    case 'openDiff':
      await openDiff(message.params.repo, resolveDiff(message.params.context))
      return null
    case 'pick':
      return handlePick(registry, message.params.repo, message.params.request)
    case 'command':
      if (message.params.name === 'openSettings') await vscode.commands.executeCommand('workbench.action.openSettings', 'gitAtlas')
      else await vscode.commands.executeCommand(COMMANDS[message.params.name])
      return null
    case 'prData':
      return pull.data()
    case 'setPrView':
      pull.views.set(message.params.change)
      return null
    case 'setInboxView':
      pull.notifications.setView(message.params.change)
      return null
    case 'prDetail':
      return pull.details.page(message.params.repo, message.params.number, message.params.parts)
    case 'prPatches':
      return pull.details.patches(message.params.repo, message.params.number)
    case 'prRun':
      return runPrAction(pull, registry, message.params.action)
    case 'run':
      return runAction({ repo: registry.require(message.params.repo) }, message.params.action)
  }
}
