import * as vscode from 'vscode'
import type { RepoInfo } from '../../core/model/repo.ts'
import type { ApiRepository, GitApi } from '../git/git-api.ts'
import { createGitRunner } from '../git/git-runner.ts'
import type { GitRunner } from '../git/git-runner.ts'
import { readParsedStatus } from '../git/read-status.ts'

const CHANGE_DEBOUNCE_MS = 250

export interface ManagedRepo {
  id: string
  name: string
  api: ApiRepository
  git: GitRunner
}

export class RepoRegistry implements vscode.Disposable {
  private readonly repos = new Map<string, ManagedRepo>()
  private readonly subscriptions = new Map<string, vscode.Disposable>()
  private readonly disposables: vscode.Disposable[] = []
  private readonly timers = new Map<string, NodeJS.Timeout>()
  private readonly changed = new vscode.EventEmitter<string>()
  private readonly listChanged = new vscode.EventEmitter<void>()
  readonly onDidChangeRepo = this.changed.event
  readonly onDidChangeList = this.listChanged.event

  private readonly api: GitApi

  constructor(api: GitApi) {
    this.api = api
    for (const repo of api.repositories) this.add(repo)
    this.disposables.push(
      api.onDidOpenRepository((repo) => {
        this.add(repo)
        this.listChanged.fire()
      }),
      api.onDidCloseRepository((repo) => {
        this.remove(repo)
        this.listChanged.fire()
      }),
    )
  }

  private add(api: ApiRepository): void {
    const id = api.rootUri.fsPath
    if (this.repos.has(id)) return
    const name = id.split('/').filter(Boolean).pop() ?? id
    this.repos.set(id, { id, name, api, git: createGitRunner(this.api.git.path, id) })
    this.subscriptions.set(id, api.state.onDidChange(() => this.schedule(id)))
  }

  private remove(api: ApiRepository): void {
    const id = api.rootUri.fsPath
    this.repos.delete(id)
    this.subscriptions.get(id)?.dispose()
    this.subscriptions.delete(id)
    clearTimeout(this.timers.get(id))
    this.timers.delete(id)
  }

  private schedule(id: string): void {
    clearTimeout(this.timers.get(id))
    this.timers.set(id, setTimeout(() => this.changed.fire(id), CHANGE_DEBOUNCE_MS))
  }

  get(id: string): ManagedRepo | undefined {
    return this.repos.get(id)
  }

  require(id: string): ManagedRepo {
    const repo = this.repos.get(id)
    if (!repo) throw new Error('This repository is no longer open.')
    return repo
  }

  all(): ManagedRepo[] {
    return [...this.repos.values()]
  }

  async describe(): Promise<RepoInfo[]> {
    return Promise.all(
      this.all().map(async (repo) => {
        const status = await readParsedStatus(repo.git).catch(() => null)
        return { id: repo.id, name: repo.name, branch: status?.branch ?? null, ahead: status?.ahead ?? 0, behind: status?.behind ?? 0 }
      }),
    )
  }

  dispose(): void {
    for (const timer of this.timers.values()) clearTimeout(timer)
    for (const disposable of [...this.disposables, ...this.subscriptions.values()]) disposable.dispose()
    this.changed.dispose()
    this.listChanged.dispose()
  }
}
