import { DEFAULT_SETTINGS, GRAPH_COLUMNS } from '../model/settings.ts'
import type { AtlasSettings, GraphColumn, SettingChange, SettingKey } from '../model/settings.ts'
import { normalizeSettings as normalizePr } from '../pr/model/settings.ts'
import { AUTOFETCH_PERIOD, HOVER_DELAY, PAGE_SIZE, PR_REFRESH, PR_STALE, clampTo } from './ranges.ts'

// What the host read from VS Code: any value may be missing or of the wrong type.
export type RawSettings = Partial<Record<SettingKey, unknown>>

const flag = (value: unknown, fallback: boolean): boolean => (typeof value === 'boolean' ? value : fallback)
const count = (value: unknown, fallback: number): number => (typeof value === 'number' && Number.isFinite(value) ? value : fallback)

// Always in table order, so the setting can list them in any order.
export function parseColumns(value: unknown): GraphColumn[] {
  if (!Array.isArray(value)) return [...DEFAULT_SETTINGS.columns]
  return GRAPH_COLUMNS.filter((column) => value.includes(column))
}

export function normalizeSettings(raw: RawSettings): AtlasSettings {
  const base = DEFAULT_SETTINGS
  // The pull request options are cleaned by the code that uses them, so there is one set of rules.
  const pr = normalizePr({
    repos: raw.prRepos,
    excludeRepos: raw.prExclude,
    orgs: raw.prOrgs,
    autoDetect: raw.prAutoDetect,
    autoDetectAllRemotes: raw.prAllRemotes,
    host: raw.prHost,
    sections: raw.prSections,
    staleDays: raw.prStale,
    refreshIntervalMinutes: raw.prRefresh,
    showAuthor: raw.prAuthor,
    statusBar: raw.prStatusBar,
    ignoreBots: raw.prBots,
    notificationsEnabled: raw.inboxEnabled,
    notifyEnabled: raw.toasts,
    notifyEvents: raw.toastEvents,
  })
  return {
    pageSize: count(raw.pageSize, base.pageSize),
    dates: raw.dates === 'absolute' ? 'absolute' : 'relative',
    columns: parseColumns(raw.columns),
    gravatar: flag(raw.gravatar, base.gravatar),
    hoverCards: flag(raw.hoverCards, base.hoverCards),
    hoverDelay: count(raw.hoverDelay, base.hoverDelay),
    statusBar: flag(raw.statusBar, base.statusBar),
    fetchOnPull: flag(raw.fetchOnPull, base.fetchOnPull),
    autoStash: flag(raw.autoStash, base.autoStash),
    pullTags: flag(raw.pullTags, base.pullTags),
    // The Git extension also accepts "all" (every remote); the panel shows it as on.
    autofetch: raw.autofetch === true || raw.autofetch === 'all',
    autofetchPeriod: count(raw.autofetchPeriod, base.autofetchPeriod),
    copilotMessages: flag(raw.copilotMessages, base.copilotMessages),
    copilotConfirm: flag(raw.copilotConfirm, base.copilotConfirm),
    copilotModel: typeof raw.copilotModel === 'string' ? raw.copilotModel.trim() : base.copilotModel,
    rebaseAutostash: flag(raw.rebaseAutostash, base.rebaseAutostash),
    rebaseBackup: flag(raw.rebaseBackup, base.rebaseBackup),
    allowForcePush: flag(raw.allowForcePush, base.allowForcePush),
    prRepos: pr.repos,
    prExclude: pr.excludeRepos,
    prOrgs: pr.orgs,
    prAutoDetect: pr.autoDetect,
    prAllRemotes: pr.autoDetectAllRemotes,
    prHost: pr.host,
    prSections: pr.sections,
    prStale: pr.staleDays,
    prRefresh: pr.refreshIntervalMinutes,
    prAuthor: pr.showAuthor,
    prStatusBar: pr.statusBar,
    prBots: pr.ignoreBots,
    inboxEnabled: pr.notificationsEnabled,
    toasts: pr.notifyEnabled,
    toastEvents: pr.notifyEvents,
  }
}

// A change from the page is kept inside the limits of its option before it is written.
export function sanitizeChange(change: SettingChange): SettingChange {
  if (change.key === 'pageSize') return { key: 'pageSize', value: clampTo(PAGE_SIZE, change.value) }
  if (change.key === 'hoverDelay') return { key: 'hoverDelay', value: clampTo(HOVER_DELAY, change.value) }
  if (change.key === 'autofetchPeriod') return { key: 'autofetchPeriod', value: clampTo(AUTOFETCH_PERIOD, change.value) }
  if (change.key === 'prStale') return { key: 'prStale', value: clampTo(PR_STALE, change.value) }
  if (change.key === 'prRefresh') return { key: 'prRefresh', value: clampTo(PR_REFRESH, change.value) }
  if (change.key === 'prHost') return { key: 'prHost', value: change.value.trim() }
  if (change.key === 'columns') return { key: 'columns', value: parseColumns(change.value) }
  if (change.key === 'copilotModel') return { key: 'copilotModel', value: change.value.trim() }
  return change
}
