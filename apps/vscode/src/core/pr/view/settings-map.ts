import type { AtlasSettings } from '../../model/settings.ts'
import type { Settings } from '../model/settings.ts'

// What the pull request code reads, taken from the options Git Atlas shows in its settings panel.
export function toPrSettings(settings: AtlasSettings): Settings {
  return {
    repos: settings.prRepos,
    excludeRepos: settings.prExclude,
    orgs: settings.prOrgs,
    autoDetect: settings.prAutoDetect,
    autoDetectAllRemotes: settings.prAllRemotes,
    host: settings.prHost,
    sections: settings.prSections,
    staleDays: settings.prStale,
    refreshIntervalMinutes: settings.prRefresh,
    showAuthor: settings.prAuthor,
    statusBar: settings.prStatusBar,
    ignoreBots: settings.prBots,
    notificationsEnabled: settings.inboxEnabled,
    notifyEnabled: settings.toasts,
    notifyEvents: settings.toastEvents,
  }
}
