import * as vscode from 'vscode'
import type { HostServices } from './handle-request.ts'
import type { SessionHub } from './session-hub.ts'
import { WebviewHost } from './webview-host.ts'

export const VIEW_ID = 'gitAtlas.view'
const PANEL_TYPE = 'gitAtlas.panel'

export class AtlasViewProvider implements vscode.WebviewViewProvider {
  private readonly extensionUri: vscode.Uri
  private readonly services: HostServices
  private readonly hub: SessionHub

  constructor(extensionUri: vscode.Uri, services: HostServices, hub: SessionHub) {
    this.extensionUri = extensionUri
    this.services = services
    this.hub = hub
  }

  private view: vscode.WebviewView | undefined
  private badge: vscode.ViewBadge | undefined

  resolveWebviewView(view: vscode.WebviewView): void {
    const host = new WebviewHost(view.webview, this.extensionUri, this.services)
    this.hub.add(host)
    this.view = view
    view.badge = this.badge
    view.onDidDispose(() => {
      this.hub.remove(host)
      if (this.view === view) this.view = undefined
    })
  }

  // The number on the Git Atlas icon: how much needs the user, from the pull requests and the inbox.
  setBadge(badge: vscode.ViewBadge | undefined): void {
    this.badge = badge
    if (this.view) this.view.badge = badge
  }
}

export class AtlasPanel {
  private readonly extensionUri: vscode.Uri
  private readonly services: HostServices
  private readonly hub: SessionHub
  private panel: vscode.WebviewPanel | null = null
  private readonly closed = new vscode.EventEmitter<void>()
  readonly onDidClose = this.closed.event

  constructor(extensionUri: vscode.Uri, services: HostServices, hub: SessionHub) {
    this.extensionUri = extensionUri
    this.services = services
    this.hub = hub
  }

  // Resolves once the tab is the active editor, or after the timeout. Commands that act on the active editor need it.
  whenActive(timeoutMs = 1500): Promise<void> {
    const panel = this.panel
    if (!panel || panel.active) return Promise.resolve()
    return new Promise((resolve) => {
      const done = () => {
        clearTimeout(timer)
        subscription.dispose()
        resolve()
      }
      const timer = setTimeout(done, timeoutMs)
      const subscription = panel.onDidChangeViewState((event) => event.webviewPanel.active && done())
    })
  }

  open(): void {
    if (this.panel) {
      this.panel.reveal()
      return
    }
    const panel = vscode.window.createWebviewPanel(PANEL_TYPE, 'Git Atlas', vscode.ViewColumn.Active, { enableScripts: true, retainContextWhenHidden: true })
    panel.iconPath = vscode.Uri.joinPath(this.extensionUri, 'media', 'atlas.svg')
    const host = new WebviewHost(panel.webview, this.extensionUri, this.services)
    this.hub.add(host)
    this.panel = panel
    panel.onDidDispose(() => {
      this.hub.remove(host)
      this.panel = null
      this.closed.fire()
    })
  }
}
