import * as vscode from 'vscode'
import { restEndpoint } from '../../core/pr/github/endpoints.ts'
import { RateLimitError } from '../../core/pr/github/errors.ts'
import { describeFailure } from '../../core/pr/github/failure-notice.ts'
import { fetchNotifications, markAllNotificationsRead, markNotificationDone, markNotificationRead, muteNotificationThread } from '../../core/pr/github/notifications.ts'
import { createRestClient } from '../../core/pr/github/rest-client.ts'
import type { RestClient } from '../../core/pr/github/rest-client.ts'
import type { GithubNotification } from '../../core/pr/model/notification.ts'
import { filterNotifications, normalizeView } from '../../core/pr/model/notification-view.ts'
import type { NotificationView } from '../../core/pr/model/notification-view.ts'
import type { Notice } from '../../core/pr/model/snapshot.ts'
import { isExcluded } from '../../core/pr/repos/repo-pattern.ts'
import { getGithubSession } from './auth.ts'
import type { LogFn } from './log.ts'
import type { RefreshReason } from './pr-store.ts'
import { readHost, readPrSettings } from './settings-source.ts'

export type NotificationStatus = 'loading' | 'disabled' | 'signedOut' | 'ready' | 'error'

// GitHub asks clients to poll notifications at most once a minute.
const MIN_GAP_MS = 60_000
const BACKGROUND_REASONS: ReadonlySet<RefreshReason> = new Set(['interval', 'focus'])
const VIEW_KEY = 'gitAtlas.inbox.view.v1'

// The inbox as github.com shows it (read and unread, not done), plus how the user chose to look at it.
export class NotificationStore implements vscode.Disposable {
  private readonly emitter = new vscode.EventEmitter<void>()
  readonly onDidChange = this.emitter.event

  private readonly memento: vscode.Memento
  private readonly log: LogFn
  private items: GithubNotification[] = []
  // Done is final on GitHub, so it waits a few seconds before it is sent, which is the time to undo it.
  private readonly pendingDone = new Map<string, ReturnType<typeof setTimeout>>()
  private currentView: NotificationView
  private currentStatus: NotificationStatus = 'loading'
  private currentNotice: Notice | undefined
  private fetchedAt: Date | undefined
  private inflight: Promise<void> | undefined
  private rerunRequested = false
  private lastStartedAt = 0
  private blockedUntil = 0

  constructor(memento: vscode.Memento, log: LogFn) {
    this.memento = memento
    this.log = log
    this.currentView = normalizeView(memento.get(VIEW_KEY))
  }

  get all(): readonly GithubNotification[] {
    return this.items.filter((item) => !this.pendingDone.has(item.id))
  }

  get visible(): GithubNotification[] {
    return filterNotifications(this.all, this.currentView)
  }

  get view(): NotificationView {
    return this.currentView
  }

  get status(): NotificationStatus {
    return this.currentStatus
  }

  get notice(): Notice | undefined {
    return this.currentNotice
  }

  get lastFetched(): Date | undefined {
    return this.fetchedAt
  }

  get unreadCount(): number {
    return this.all.filter((item) => item.unread).length
  }

  setView(change: Partial<NotificationView>): void {
    this.currentView = normalizeView({ ...this.currentView, ...change })
    void this.memento.update(VIEW_KEY, this.currentView)
    this.emitter.fire()
  }

  rerender(): void {
    this.emitter.fire()
  }

  // Notifications do not depend on the workspace, so folder and repository events are ignored here.
  refresh(reason: RefreshReason): Promise<void> {
    if (reason === 'workspace' || this.shouldSkip(reason)) return Promise.resolve()
    if (this.inflight) {
      if (!BACKGROUND_REASONS.has(reason)) this.rerunRequested = true
      return this.inflight
    }
    this.inflight = this.refreshLoop().finally(() => {
      this.inflight = undefined
    })
    return this.inflight
  }

  async markRead(id: string): Promise<void> {
    await this.write((client) => markNotificationRead(client, id))
    this.items = this.items.map((item) => (item.id === id ? { ...item, unread: false } : item))
    this.emitter.fire()
  }

  // Muting also takes the thread out of the inbox, as "Unsubscribe" does on github.com.
  async mute(id: string): Promise<void> {
    await this.write((client) => muteNotificationThread(client, id))
    await this.markDone(id)
  }

  async markDone(id: string): Promise<void> {
    await this.write((client) => markNotificationDone(client, id))
    this.items = this.items.filter((item) => item.id !== id)
    this.emitter.fire()
  }

  // Hides the thread now and tells GitHub after `delayMs`, unless `undoDone` comes first.
  queueDone(id: string, delayMs: number): void {
    if (this.pendingDone.has(id)) return
    this.pendingDone.set(id, setTimeout(() => void this.sendDone(id), delayMs))
    this.emitter.fire()
  }

  undoDone(id: string): void {
    clearTimeout(this.pendingDone.get(id))
    if (this.pendingDone.delete(id)) this.emitter.fire()
  }

  // Sends what is still waiting, for when the window closes.
  async flushDone(): Promise<void> {
    const ids = [...this.pendingDone.keys()]
    for (const id of ids) clearTimeout(this.pendingDone.get(id))
    await Promise.all(ids.map((id) => this.sendDone(id)))
  }

  private async sendDone(id: string): Promise<void> {
    try {
      await this.markDone(id)
    } catch (error) {
      this.log(`Marking a notification as done failed: ${error instanceof Error ? error.message : String(error)}`)
      this.currentNotice = { level: 'warning', text: `⚠️ Could not mark the notification as done: ${error instanceof Error ? error.message : String(error)}` }
    } finally {
      this.pendingDone.delete(id)
      this.emitter.fire()
    }
  }

  async markAllRead(): Promise<void> {
    await this.write((client) => markAllNotificationsRead(client, new Date()))
    this.items = this.items.map((item) => ({ ...item, unread: false }))
    this.emitter.fire()
  }

  dispose(): void {
    for (const timer of this.pendingDone.values()) clearTimeout(timer)
    this.emitter.dispose()
  }

  private async client(): Promise<RestClient | undefined> {
    const host = readHost(readPrSettings())
    const session = await getGithubSession(host, 'silent')
    if (!session) return undefined
    return createRestClient({ baseUrl: restEndpoint(host), getToken: async () => session.accessToken })
  }

  private async write(action: (client: RestClient) => Promise<void>): Promise<void> {
    const client = await this.client()
    if (!client) throw new Error('Not signed in to GitHub')
    await action(client)
  }

  private shouldSkip(reason: RefreshReason): boolean {
    if (!BACKGROUND_REASONS.has(reason)) return false
    return Date.now() < this.blockedUntil || Date.now() - this.lastStartedAt < MIN_GAP_MS
  }

  private async refreshLoop(): Promise<void> {
    do {
      this.rerunRequested = false
      this.lastStartedAt = Date.now()
      await this.load()
    } while (this.rerunRequested)
  }

  private async load(): Promise<void> {
    const settings = readPrSettings()
    if (!settings.notificationsEnabled) {
      this.currentStatus = 'disabled'
      this.items = []
      this.currentNotice = undefined
      this.emitter.fire()
      return
    }
    try {
      const client = await this.client()
      if (!client) {
        this.currentStatus = 'signedOut'
        this.items = []
        this.currentNotice = undefined
      } else {
        const found = await fetchNotifications(client)
        this.items = found.filter((item) => !isExcluded(item.repo, settings.excludeRepos))
        this.fetchedAt = new Date()
        this.currentStatus = 'ready'
        this.currentNotice = undefined
        this.blockedUntil = 0
        this.log(`Fetched ${this.items.length} inbox notifications (${this.unreadCount} unread)`)
      }
    } catch (error) {
      this.log(`Notifications failed: ${error instanceof Error ? `${error.name}: ${error.message}` : String(error)}`)
      if (error instanceof RateLimitError) this.blockedUntil = error.retryAt.getTime()
      this.currentNotice = describeFailure(error, this.fetchedAt)
      this.currentStatus = this.fetchedAt ? 'ready' : 'error'
    }
    this.emitter.fire()
  }
}
