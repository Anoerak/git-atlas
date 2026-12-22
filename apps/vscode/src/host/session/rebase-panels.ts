import * as vscode from 'vscode'
import type { HostServices } from './handle-request.ts'
import { WebviewHost } from './webview-host.ts'

const PANEL_TYPE = 'gitAtlas.rebase'

// One editor tab per repository and base; asking again for the same plan brings its tab forward.
export class RebasePanels implements vscode.Disposable {
  private readonly extensionUri: vscode.Uri
  private readonly services: HostServices
  private readonly panels = new Map<string, vscode.WebviewPanel>()

  constructor(extensionUri: vscode.Uri, services: HostServices) {
    this.extensionUri = extensionUri
    this.services = services
  }

  async open(repo: string, onto: string): Promise<void> {
    const key = `${repo}|${onto}`
    const existing = this.panels.get(key)
    if (existing) {
      existing.reveal()
      return
    }
    const git = this.services.registry.require(repo).git
    const branch = (await git.probe(['symbolic-ref', '--short', '-q', 'HEAD']))?.trim()
    const panel = vscode.window.createWebviewPanel(PANEL_TYPE, branch ? `Rebase ${branch}` : 'Interactive rebase', vscode.ViewColumn.Active, { enableScripts: true, retainContextWhenHidden: true })
    panel.iconPath = vscode.Uri.joinPath(this.extensionUri, 'media', 'atlas.svg')
    const host = new WebviewHost(panel.webview, this.extensionUri, this.services, { kind: 'rebase', repo, onto, close: () => panel.dispose() })
    this.panels.set(key, panel)
    panel.onDidDispose(() => {
      host.dispose()
      this.panels.delete(key)
      // The rebase may have changed the branch; the graph draws what is there now.
      void vscode.commands.executeCommand('gitAtlas.refresh')
    })
  }

  dispose(): void {
    for (const panel of [...this.panels.values()]) panel.dispose()
  }
}
