// Serves the real webview, driven by the real host code, over HTTP so it can be opened in a browser.
// Only the VS Code window, the git extension and the webview transport are faked.
import { readFileSync } from 'node:fs'
import { createServer } from 'node:http'
import type { IncomingMessage, ServerResponse } from 'node:http'
import { tmpdir } from 'node:os'
import { basename, join, resolve } from 'node:path'
import * as vscode from 'vscode'
import type { RequestMessage } from '../../src/core/protocol/messages.ts'
import type { GitApi } from '../../src/host/git/git-api.ts'
import { RepoRegistry } from '../../src/host/repos/repo-registry.ts'
import { PinsStore } from '../../src/host/session/pins-store.ts'
import { PrefsStore } from '../../src/host/session/prefs-store.ts'
import { WebviewHost } from '../../src/host/session/webview-host.ts'
import type { PageKind } from '../../src/host/session/webview-host.ts'
import { fakeApi } from '../smoke/harness.ts'
import { answers, fakeModel, lmScript, recorded } from '../smoke/vscode-stub.ts'
import { seedMockupRepo } from './seed-mockup-repo.mjs'
import { themeCss } from './theme-css.ts'
import { harnessPull } from './pr-hub.ts'
import type { PullRequests } from '../../src/host/pr/pull-requests.ts'

const ROOT = resolve('.')
const PORT = Number(process.env.PORT ?? 4377)
const ORIGIN = `http://localhost:${PORT}`
const REPO_DIR = process.env.REPO ?? join(tmpdir(), 'git-atlas-ui', 'harbor-api')
const ASSETS: Record<string, string> = { 'main.css': 'text/css', 'main.js': 'text/javascript', 'rebase.js': 'text/javascript' }

Object.assign(process.env, {
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Ada Tester',
  GIT_AUTHOR_EMAIL: 'ada@example.com',
  GIT_COMMITTER_NAME: 'Ada Tester',
  GIT_COMMITTER_EMAIL: 'ada@example.com',
})
if (!process.env.REPO) seedMockupRepo(REPO_DIR)

// Copilot is stood in for by a model that always gives one message, so the commit box button can be tried.
Object.assign(lmScript, {
  models: [fakeModel('gpt-4.1'), fakeModel('gpt-5-mini')],
  reply: 'Add jittered retry to the limiter client\n\nRetries now wait a random fraction of the backoff, so clients do not all return at once after a 429.',
})

const saved = new Map<string, unknown>()
const memento = { get: (key: string, fallback?: unknown) => saved.get(key) ?? fallback, update: (key: string, value: unknown) => Promise.resolve(void saved.set(key, value)), keys: () => [...saved.keys()] }
const changed = new vscode.EventEmitter<never>()
// REPO2 opens a second repository, to try the choice of the repository to open with.
const apiRepos = [REPO_DIR, ...(process.env.REPO2 ? [process.env.REPO2] : [])].map((dir) => ({ ...fakeApi(dir), rootUri: vscode.Uri.file(dir), state: { onDidChange: changed.event } }))
const gitApi = { git: { path: 'git' }, repositories: apiRepos, onDidOpenRepository: new vscode.EventEmitter<never>().event, onDidCloseRepository: new vscode.EventEmitter<never>().event }
const registry = new RepoRegistry(gitApi as unknown as GitApi)
const prefs = new PrefsStore(memento as unknown as vscode.Memento)

interface FakePage {
  html: () => string
  send: (message: RequestMessage) => Promise<{ reply: unknown; events: unknown[] }>
  // An event the host sends on its own, delivered with the next reply.
  deliver: (event: unknown) => void
}

// One page of the real webview host, with the transport faked: the graph, or a rebase editor.
function fakePage(page: PageKind, pull: PullRequests): FakePage {
  const waiters = new Map<number, (message: unknown) => void>()
  const events: unknown[] = []
  let receive: (message: unknown) => void = () => undefined
  const webview = {
    options: {},
    html: '',
    cspSource: ORIGIN,
    asWebviewUri: (uri: { path: string }) => ({ toString: () => `${ORIGIN}/assets/${basename(uri.path)}` }),
    onDidReceiveMessage: (listener: (message: unknown) => void) => {
      receive = listener
      return { dispose: () => undefined }
    },
    postMessage: (message: { id?: number }) => {
      if (message.id !== undefined) waiters.get(message.id)?.(message)
      else events.push(message)
      return Promise.resolve(true)
    },
  }
  new WebviewHost(webview as unknown as vscode.Webview, vscode.Uri.file(ROOT), { registry, prefs, pins: new PinsStore(memento as unknown as vscode.Memento), pull }, page)
  return {
    html: () => webview.html,
    send: (message) => {
      const reply = new Promise((done) => waiters.set(message.id, done))
      receive(message)
      return reply.then((answer) => ({ reply: answer, events: events.splice(0) }))
    },
    deliver: (event) => void events.push(event),
  }
}

const pull = harnessPull({ repoId: REPO_DIR, push: (data) => graphPage.deliver({ event: 'pr', data }) })
const graphPage: FakePage = fakePage({ kind: 'graph' }, pull)
let rebasePage: FakePage | null = null
const closed: unknown[] = []

function pageFor(html: string, scheme: 'dark' | 'light', rpc: string): string {
  const nonce = /nonce-([^']+)'/.exec(html)![1]!
  const shim = `<script nonce="${nonce}">
window.acquireVsCodeApi = () => ({
  postMessage: (message) => fetch('${rpc}', { method: 'POST', body: JSON.stringify(message) }).then((r) => r.json()).then(({ reply, events }) => { for (const event of events) window.postMessage(event, '*'); window.postMessage(reply, '*') }),
  getState: () => undefined,
  setState: () => undefined,
})
document.addEventListener('DOMContentLoaded', () => document.body.classList.add('vscode-${scheme}'))
</script>`
  return html
    .replace("default-src 'none';", `default-src 'none'; connect-src ${ORIGIN};`)
    .replace('<head>', `<head>\n<link rel="stylesheet" href="/theme.css?scheme=${scheme}">\n${shim}`)
}

const readBody = (request: IncomingMessage) => new Promise<string>((done) => {
  const chunks: Buffer[] = []
  request.on('data', (chunk: Buffer) => chunks.push(chunk))
  request.on('end', () => done(Buffer.concat(chunks).toString('utf8')))
})

function send(response: ServerResponse, type: string, body: string): void {
  response.writeHead(200, { 'content-type': type, 'cache-control': 'no-store' })
  response.end(body)
}

async function route(request: IncomingMessage, response: ServerResponse): Promise<void> {
  const url = new URL(request.url ?? '/', ORIGIN)
  const scheme = url.searchParams.get('scheme') === 'light' ? 'light' : 'dark'
  const asset = ASSETS[basename(url.pathname)]
  if (url.pathname === '/') send(response, 'text/html', pageFor(graphPage.html(), scheme, '/rpc'))
  else if (url.pathname === '/rebase') {
    const onto = url.searchParams.get('onto') ?? 'main'
    rebasePage = fakePage({ kind: 'rebase', repo: REPO_DIR, onto, close: () => void closed.push(onto) }, pull)
    send(response, 'text/html', pageFor(rebasePage.html(), scheme, '/rpc?page=rebase'))
  }
  else if (url.pathname === '/theme.css') send(response, 'text/css', themeCss(scheme))
  else if (url.pathname.startsWith('/assets/') && asset) send(response, asset, readFileSync(join(ROOT, 'dist', 'webview', basename(url.pathname)), 'utf8'))
  else if (url.pathname === '/rpc') {
    const message = JSON.parse(await readBody(request)) as RequestMessage
    const page = url.searchParams.get('page') === 'rebase' && rebasePage ? rebasePage : graphPage
    send(response, 'application/json', JSON.stringify(await page.send(message)))
  } else if (url.pathname === '/__script') {
    Object.assign(answers, { confirm: [], texts: [], picks: [], many: [], ...(JSON.parse(await readBody(request)) as object) })
    send(response, 'text/plain', 'ok')
  } else if (url.pathname === '/__recorded') send(response, 'application/json', JSON.stringify({ ...recorded, closedRebase: closed }))
  else if (url.pathname === '/__reset') {
    if (!process.env.REPO) seedMockupRepo(REPO_DIR)
    saved.clear()
    send(response, 'text/plain', 'ok')
  } else {
    response.writeHead(404)
    response.end()
  }
}

createServer((request, response) => void route(request, response).catch((error: unknown) => {
  response.writeHead(500)
  response.end(String(error))
})).listen(PORT, () => console.log(`Git Atlas harness on ${ORIGIN} (repo ${REPO_DIR})`))
