import * as vscode from 'vscode'
import { formatClock } from '../../core/pr/format/age.ts'
import { describeFailure, samlNotice } from '../../core/pr/github/failure-notice.ts'
import { RateLimitError } from '../../core/pr/github/errors.ts'
import type { Notice, Snapshot } from '../../core/pr/model/snapshot.ts'
import type { RepoSet } from '../../core/pr/repos/repo-set.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import type { LogFn } from './log.ts'
import { runRefresh } from './refresh-pipeline.ts'
import type { FetchStamp, RefreshOutcome } from './refresh-pipeline.ts'
import { loadSnapshot, saveSnapshot } from './snapshot-cache.ts'
import type { LocalRepo } from './local-repos.ts'

export type StoreStatus = 'loading' | 'signedOut' | 'noRepos' | 'ready' | 'error'
export type RefreshReason = 'startup' | 'manual' | 'interval' | 'focus' | 'workspace' | 'settings' | 'auth'

const FOCUS_THROTTLE_MS = 60_000
const BACKGROUND_REASONS: ReadonlySet<RefreshReason> = new Set(['interval', 'focus'])

export class PrStore implements vscode.Disposable {
  private readonly emitter = new vscode.EventEmitter<void>()
  readonly onDidChange = this.emitter.event

  private readonly memento: vscode.Memento
  private readonly registry: RepoRegistry
  private readonly log: LogFn
  private current: Snapshot | undefined
  private currentStatus: StoreStatus = 'loading'
  private currentNotice: Notice | undefined
  private currentRepoSet: RepoSet = { repos: [], excluded: [], invalid: [] }
  private localRepos: LocalRepo[] = []
  private inflight: Promise<void> | undefined
  private rerunReason: RefreshReason | undefined
  private lastFetch: FetchStamp | undefined
  private lastStartedAt = 0
  private blockedUntil = 0

  constructor(memento: vscode.Memento, registry: RepoRegistry, log: LogFn) {
    this.memento = memento
    this.registry = registry
    this.log = log
    this.current = loadSnapshot(memento)
    if (this.current) {
      this.currentNotice = { level: 'info', text: `Showing cached data from ${formatClock(new Date(this.current.fetchedAt))}, refreshing…` }
    }
  }

  get snapshot(): Snapshot | undefined {
    return this.current
  }

  get status(): StoreStatus {
    return this.currentStatus
  }

  get notice(): Notice | undefined {
    return this.currentNotice
  }

  get repoSet(): RepoSet {
    return this.currentRepoSet
  }

  get showsTree(): boolean {
    return this.current !== undefined && this.currentStatus !== 'signedOut' && this.currentStatus !== 'noRepos'
  }

  get local(): readonly LocalRepo[] {
    return this.localRepos
  }

  findLocalRepo(slug: string): LocalRepo | undefined {
    return this.localRepos.find((repo) => repo.slug.toLowerCase() === slug.toLowerCase())
  }

  rerender(): void {
    this.emitter.fire()
  }

  // Callers awaiting a refresh also wait for the one rerun that a change made while it was running.
  refresh(reason: RefreshReason): Promise<void> {
    if (this.shouldSkip(reason)) return Promise.resolve()
    if (this.inflight) {
      // A rerun that is only about the workspace may be skipped, so any other reason takes over.
      if (!BACKGROUND_REASONS.has(reason) && (this.rerunReason === undefined || this.rerunReason === 'workspace')) this.rerunReason = reason
      return this.inflight
    }
    this.inflight = this.refreshLoop(reason).finally(() => {
      this.inflight = undefined
    })
    return this.inflight
  }

  dispose(): void {
    this.emitter.dispose()
  }

  private async refreshLoop(first: RefreshReason): Promise<void> {
    let reason: RefreshReason | undefined = first
    while (reason !== undefined) {
      this.rerunReason = undefined
      this.lastStartedAt = Date.now()
      this.log(`Refreshing (${reason})`)
      try {
        this.apply(await runRefresh(this.registry, this.log, reason === 'workspace' ? this.lastFetch : undefined))
      } catch (error) {
        this.applyFailure(error)
        this.emitter.fire()
      }
      reason = this.rerunReason
    }
  }

  private shouldSkip(reason: RefreshReason): boolean {
    if (!BACKGROUND_REASONS.has(reason)) return false
    if (Date.now() < this.blockedUntil) return true
    return reason === 'focus' && Date.now() - this.lastStartedAt < FOCUS_THROTTLE_MS
  }

  private apply(outcome: RefreshOutcome): void {
    if (outcome.kind === 'unchanged') {
      this.log('Repositories unchanged since the last fetch, nothing to do')
      return
    }
    this.lastFetch = undefined
    this.currentRepoSet = outcome.repoSet
    this.localRepos = outcome.localRepos
    if (this.current && this.current.host !== outcome.host) this.current = undefined

    switch (outcome.kind) {
      case 'noRepos':
      case 'signedOut':
        this.currentStatus = outcome.kind
        this.currentNotice = undefined
        break
      case 'fetched':
        this.applySnapshot(outcome.snapshot, outcome.warnings, outcome.samlBlocked)
        if (!outcome.samlBlocked) this.lastFetch = { key: outcome.key, at: Date.now() }
        break
      case 'failed':
        this.applyFailure(outcome.error)
        break
    }
    this.emitter.fire()
  }

  private applySnapshot(snapshot: Snapshot, warnings: string[], samlBlocked: boolean): void {
    this.current = snapshot
    this.currentStatus = 'ready'
    this.blockedUntil = 0
    if (samlBlocked) this.currentNotice = samlNotice()
    else this.currentNotice = warnings.length > 0 ? { level: 'warning', text: `⚠️ Some results may be missing: ${warnings[0]}` } : undefined
    if (samlBlocked) this.log('GitHub refused the token for at least one organization (SAML single sign-on); results are incomplete')
    warnings.forEach((warning) => this.log(`GitHub warning: ${warning}`))
    void saveSnapshot(this.memento, snapshot)
    this.log(`Fetched ${snapshot.mine.length} authored and ${snapshot.review.length} review-requested pull requests`)
  }

  private applyFailure(error: unknown): void {
    this.log(`Refresh failed: ${error instanceof Error ? `${error.name}: ${error.message}` : String(error)}`)
    if (error instanceof RateLimitError) this.blockedUntil = error.retryAt.getTime()
    this.currentNotice = describeFailure(error, this.current ? new Date(this.current.fetchedAt) : undefined)
    this.currentStatus = this.current ? 'ready' : 'error'
  }
}
