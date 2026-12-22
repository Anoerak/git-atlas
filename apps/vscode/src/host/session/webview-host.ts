import { randomBytes } from 'node:crypto'
import * as vscode from 'vscode'
import type { EventMessage, RequestMessage, ResponseMessage } from '../../core/protocol/messages.ts'
import { handleRequest } from './handle-request.ts'
import type { HostServices } from './handle-request.ts'
import { pageTemplate, rebasePageTemplate } from './page-template.ts'

function isRequest(message: unknown): message is RequestMessage {
  return typeof message === 'object' && message !== null && typeof (message as RequestMessage).id === 'number' && typeof (message as RequestMessage).type === 'string'
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

export function webviewOptions(extensionUri: vscode.Uri): vscode.WebviewOptions {
  return { enableScripts: true, localResourceRoots: [vscode.Uri.joinPath(extensionUri, 'dist', 'webview'), vscode.Uri.joinPath(extensionUri, 'media')] }
}

// The graph, or the editor of one interactive rebase.
export type PageKind = { kind: 'graph' } | { kind: 'rebase'; repo: string; onto: string; close: () => void }

const escapeAttribute = (text: string): string => text.replaceAll('&', '&amp;').replaceAll('"', '&quot;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')

function renderHtml(webview: vscode.Webview, extensionUri: vscode.Uri, page: PageKind): string {
  const asset = (name: string) => webview.asWebviewUri(vscode.Uri.joinPath(extensionUri, 'dist', 'webview', name)).toString()
  const rebase = page.kind === 'rebase'
  // A function replacer keeps `$` in a branch name from being read as a replacement pattern.
  return (rebase ? rebasePageTemplate : pageTemplate)
    .replaceAll('{{cspSource}}', webview.cspSource)
    .replaceAll('{{nonce}}', randomBytes(16).toString('base64'))
    .replaceAll('{{styleUri}}', asset('main.css'))
    .replaceAll('{{scriptUri}}', asset(rebase ? 'rebase.js' : 'main.js'))
    .replaceAll('{{repo}}', () => (rebase ? escapeAttribute(page.repo) : ''))
    .replaceAll('{{onto}}', () => (rebase ? escapeAttribute(page.onto) : ''))
}

export class WebviewHost implements vscode.Disposable {
  private readonly webview: vscode.Webview
  private readonly services: HostServices
  private readonly page: PageKind
  private readonly subscription: vscode.Disposable

  constructor(webview: vscode.Webview, extensionUri: vscode.Uri, services: HostServices, page: PageKind = { kind: 'graph' }) {
    this.webview = webview
    this.services = services
    this.page = page
    webview.options = webviewOptions(extensionUri)
    webview.html = renderHtml(webview, extensionUri, page)
    this.subscription = webview.onDidReceiveMessage((message: unknown) => void this.onMessage(message))
  }

  post(message: EventMessage | ResponseMessage): void {
    void this.webview.postMessage(message)
  }

  private async onMessage(message: unknown): Promise<void> {
    if (!isRequest(message)) return
    try {
      this.post({ id: message.id, ok: true, result: await handleRequest(this.services, message, this.page.kind === 'rebase' ? { close: this.page.close } : {}) })
    } catch (error) {
      this.post({ id: message.id, ok: false, error: messageOf(error) })
    }
  }

  dispose(): void {
    this.subscription.dispose()
  }
}
