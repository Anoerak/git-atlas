import { DEFAULT_VIEW } from '../model/notification-view.ts'
import { DEFAULT_PR_VIEW } from '../model/pr-view.ts'
import { normalizeSettings } from '../model/settings.ts'
import { buildInboxPage } from './inbox-page.ts'
import type { PrData } from './pr-data.ts'
import { buildPrPage } from './pr-page.ts'

// What the pages hold before the host has said anything: nothing, still loading.
export function emptyPrData(now = new Date()): PrData {
  const none = new Map<string, string>()
  return {
    pr: buildPrPage({ status: 'loading', notice: undefined, snapshot: undefined, settings: normalizeSettings({}), view: DEFAULT_PR_VIEW, notifications: [], repoCount: 0, localRepos: none, now }),
    inbox: buildInboxPage({ status: 'loading', notice: undefined, fetchedAt: undefined, notifications: [], view: DEFAULT_VIEW, localRepos: none, now }),
    overview: { installed: false, importable: false },
  }
}
