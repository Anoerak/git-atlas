import * as vscode from 'vscode'
import { buildInboxPage } from '../../core/pr/view/inbox-page.ts'
import { buildPrPage } from '../../core/pr/view/pr-page.ts'
import type { PrData } from '../../core/pr/view/pr-data.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { debounce } from './debounce.ts'
import { prLog } from './log.ts'
import { NotificationStore } from './notification-store.ts'
import { overviewNotice } from './overview-import.ts'
import { PrStore } from './pr-store.ts'
import { PrViewStore } from './pr-view-store.ts'
import { PullDetails } from './pull-details.ts'
import { registerRefreshTriggers } from './refresh-triggers.ts'
import { readPrSettings } from './settings-source.ts'

const CHANGE_SETTLE_MS = 50

// The pull requests and the inbox of the signed-in user: what was fetched, how the user chose to look at it,
// and the numbers the rest of the extension shows (badge, status bar, toasts).
export class PullRequests implements vscode.Disposable {
  readonly store: PrStore
  readonly notifications: NotificationStore
  readonly views: PrViewStore
  readonly details = new PullDetails()
  private readonly changed = new vscode.EventEmitter<void>()
  private readonly subscriptions: vscode.Disposable[]
  readonly onDidChange = this.changed.event
  private readonly registry: RepoRegistry

  constructor(memento: vscode.Memento, registry: RepoRegistry) {
    this.registry = registry
    this.store = new PrStore(memento, registry, prLog)
    this.notifications = new NotificationStore(memento, prLog)
    this.views = new PrViewStore(memento)
    // The stores report together after a refresh, so one change is sent instead of three.
    const notify = debounce(() => this.changed.fire(), CHANGE_SETTLE_MS)
    this.subscriptions = [
      this.store.onDidChange(notify),
      this.notifications.onDidChange(notify),
      this.views.onDidChange(notify),
      registerRefreshTriggers(registry, this.store, this.notifications),
    ]
  }

  // Looks for the pull requests and the inbox; called once the extension is up.
  start(): void {
    void this.store.refresh('startup')
    void this.notifications.refresh('startup')
  }

  data(now = new Date()): PrData {
    const settings = readPrSettings()
    const localRepos = new Map(this.store.local.map((repo) => [repo.slug.toLowerCase(), repo.repoId] as const))
    const pr = buildPrPage({
      status: this.store.status,
      notice: this.store.notice,
      snapshot: this.store.snapshot,
      settings,
      view: this.views.view,
      notifications: this.notifications.all,
      repoCount: this.store.repoSet.repos.length,
      localRepos,
      now,
    })
    const inbox = buildInboxPage({
      status: this.notifications.status,
      notice: this.notifications.notice,
      fetchedAt: this.notifications.lastFetched,
      notifications: this.notifications.all,
      view: this.notifications.view,
      localRepos,
      now,
    })
    return { pr, inbox, overview: overviewNotice() }
  }

  dispose(): void {
    this.subscriptions.forEach((subscription) => subscription.dispose())
    this.changed.dispose()
    this.store.dispose()
    this.notifications.dispose()
    this.views.dispose()
  }
}
