import * as vscode from 'vscode'
import { registerCommands } from './host/commands/register-commands.ts'
import { DIFF_SCHEME, DiffContentProvider } from './host/content/diff-content-provider.ts'
import { loadGitApi } from './host/git/git-api.ts'
import { watchNews } from './host/pr/news-watcher.ts'
import { showNewsToast } from './host/pr/news-toast.ts'
import { registerPrCommands } from './host/pr/pr-commands.ts'
import { createPrStatusBar } from './host/pr/pr-status-bar.ts'
import { PullRequests } from './host/pr/pull-requests.ts'
import { flushPending } from './host/pr/pr-actions.ts'
import { promptOnSamlBlock } from './host/pr/saml-prompt.ts'
import { RepoRegistry } from './host/repos/repo-registry.ts'
import { AtlasPanel, AtlasViewProvider, VIEW_ID } from './host/session/atlas-view.ts'
import { PinsStore } from './host/session/pins-store.ts'
import { PrefsStore } from './host/session/prefs-store.ts'
import { RebasePanels } from './host/session/rebase-panels.ts'
import { selectedRepoId } from './host/session/selection.ts'
import { SessionHub } from './host/session/session-hub.ts'
import { attentionText } from './core/pr/format/attention-text.ts'
import { FullScreen } from './host/ui/full-screen.ts'
import { affectsSettings, readSettings } from './host/settings/read-settings.ts'
import { createStatusBar } from './host/ui/status-bar.ts'

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  const api = await loadGitApi()
  if (!api) {
    void vscode.window.showErrorMessage('Git Atlas needs the built-in Git extension, which is not available.')
    return
  }
  const registry = new RepoRegistry(api)
  const pull = new PullRequests(context.globalState, registry)
  const services = { registry, prefs: new PrefsStore(context.workspaceState), pins: new PinsStore(context.workspaceState), pull }
  const hub = new SessionHub()
  const view = new AtlasViewProvider(context.extensionUri, services, hub)
  const panel = new AtlasPanel(context.extensionUri, services, hub)
  const rebases = new RebasePanels(context.extensionUri, services)
  const fullScreen = new FullScreen(panel, () => vscode.window.tabGroups.all.length)

  context.subscriptions.push(
    registry,
    pull,
    rebases,
    vscode.workspace.registerTextDocumentContentProvider(DIFF_SCHEME, new DiffContentProvider(registry)),
    vscode.window.registerWebviewViewProvider(VIEW_ID, view, { webviewOptions: { retainContextWhenHidden: true } }),
    registry.onDidChangeRepo((repo) => hub.broadcast({ event: 'changed', repo })),
    vscode.workspace.onDidChangeConfiguration((change) => {
      if (affectsSettings(change)) hub.broadcast({ event: 'settings', settings: readSettings() })
    }),
    registry.onDidChangeList(async () => {
      await services.prefs.applyStart((id) => registry.get(id) !== undefined)
      hub.broadcast({ event: 'repos', repos: await registry.describe(), repo: selectedRepoId(registry, services.prefs) })
    }),
    pull.onDidChange(() => {
      const data = pull.data()
      hub.broadcast({ event: 'pr', data })
      const { attention } = data.pr
      view.setBadge(attention.total > 0 ? { value: attention.total, tooltip: attentionText(attention) ?? '' } : undefined)
    }),
    watchNews(pull, context.globalState, (items) => showNewsToast(pull, items)),
    promptOnSamlBlock(pull),
    createPrStatusBar(pull),
    fullScreen,
    createStatusBar(fullScreen),
    ...registerCommands({ services, hub, panel, rebases, fullScreen }),
    ...registerPrCommands(pull, registry, hub),
    { dispose: () => void flushPending(pull) },
  )
  pull.start()
}

export function deactivate(): void {}
