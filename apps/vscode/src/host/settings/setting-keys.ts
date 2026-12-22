import type { SettingKey } from '../../core/model/settings.ts'

export interface SettingLocation {
  // The configuration section, `gitAtlas` or the built-in `git`.
  section: 'gitAtlas' | 'git'
  name: string
  // True for the options that Git Atlas owns, which Reset puts back; the git ones are shared with Source Control.
  owned: boolean
}

export const SETTING_LOCATIONS: Record<SettingKey, SettingLocation> = {
  pageSize: { section: 'gitAtlas', name: 'graph.pageSize', owned: true },
  dates: { section: 'gitAtlas', name: 'graph.dates', owned: true },
  columns: { section: 'gitAtlas', name: 'graph.columns', owned: true },
  gravatar: { section: 'gitAtlas', name: 'avatars.gravatar', owned: true },
  hoverCards: { section: 'gitAtlas', name: 'graph.hoverCards', owned: true },
  hoverDelay: { section: 'gitAtlas', name: 'graph.hoverDelay', owned: true },
  statusBar: { section: 'gitAtlas', name: 'statusBar.enabled', owned: true },
  fetchOnPull: { section: 'git', name: 'fetchOnPull', owned: false },
  autoStash: { section: 'git', name: 'autoStash', owned: false },
  pullTags: { section: 'git', name: 'pullTags', owned: false },
  autofetch: { section: 'git', name: 'autofetch', owned: false },
  autofetchPeriod: { section: 'git', name: 'autofetchPeriod', owned: false },
  copilotMessages: { section: 'gitAtlas', name: 'commitMessage.enabled', owned: true },
  copilotConfirm: { section: 'gitAtlas', name: 'commitMessage.confirmBeforeSending', owned: true },
  copilotModel: { section: 'gitAtlas', name: 'commitMessage.model', owned: true },
  rebaseAutostash: { section: 'gitAtlas', name: 'rebase.autostash', owned: true },
  rebaseBackup: { section: 'gitAtlas', name: 'rebase.backupBranch', owned: true },
  allowForcePush: { section: 'git', name: 'allowForcePush', owned: false },
  prRepos: { section: 'gitAtlas', name: 'pullRequests.repos', owned: true },
  prExclude: { section: 'gitAtlas', name: 'pullRequests.excludeRepos', owned: true },
  prOrgs: { section: 'gitAtlas', name: 'pullRequests.orgs', owned: true },
  prAutoDetect: { section: 'gitAtlas', name: 'pullRequests.autoDetect', owned: true },
  prAllRemotes: { section: 'gitAtlas', name: 'pullRequests.autoDetectAllRemotes', owned: true },
  prHost: { section: 'gitAtlas', name: 'pullRequests.host', owned: true },
  prSections: { section: 'gitAtlas', name: 'pullRequests.sections', owned: true },
  prStale: { section: 'gitAtlas', name: 'pullRequests.staleDays', owned: true },
  prRefresh: { section: 'gitAtlas', name: 'pullRequests.refreshIntervalMinutes', owned: true },
  prAuthor: { section: 'gitAtlas', name: 'pullRequests.showAuthor', owned: true },
  prStatusBar: { section: 'gitAtlas', name: 'pullRequests.statusBar', owned: true },
  prBots: { section: 'gitAtlas', name: 'pullRequests.ignoreBots', owned: true },
  inboxEnabled: { section: 'gitAtlas', name: 'inbox.enabled', owned: true },
  toasts: { section: 'gitAtlas', name: 'alerts.toasts', owned: true },
  toastEvents: { section: 'gitAtlas', name: 'alerts.events', owned: true },
}

export const SETTING_KEYS = Object.keys(SETTING_LOCATIONS) as SettingKey[]

export const fullName = (location: SettingLocation): string => `${location.section}.${location.name}`
