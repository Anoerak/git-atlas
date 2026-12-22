// The options of the PR Overview extension and the Git Atlas option each one becomes.
export const OVERVIEW_OPTIONS: readonly (readonly [from: string, to: string])[] = [
  ['repos', 'pullRequests.repos'],
  ['excludeRepos', 'pullRequests.excludeRepos'],
  ['orgs', 'pullRequests.orgs'],
  ['autoDetect', 'pullRequests.autoDetect'],
  ['autoDetectAllRemotes', 'pullRequests.autoDetectAllRemotes'],
  ['host', 'pullRequests.host'],
  ['sections', 'pullRequests.sections'],
  ['staleDays', 'pullRequests.staleDays'],
  ['refreshIntervalMinutes', 'pullRequests.refreshIntervalMinutes'],
  ['showAuthor', 'pullRequests.showAuthor'],
  ['statusBar', 'pullRequests.statusBar'],
  ['ignoreBots', 'pullRequests.ignoreBots'],
  ['notifications.enabled', 'inbox.enabled'],
  ['notify.enabled', 'alerts.toasts'],
  ['notify.events', 'alerts.events'],
]

export type Level = 'global' | 'workspace'

// What `inspect` says about one option: the value a level holds, or undefined when it holds none.
export interface Held {
  global: unknown
  workspace: unknown
}

export interface ImportStep {
  option: string
  level: Level
  value: unknown
}

const LEVELS: readonly Level[] = ['global', 'workspace']

// Copies what PR Overview holds at each level to the Git Atlas option, unless that option already has a value
// at that level, so nothing the user chose in Git Atlas is overwritten.
export function planImport(overview: Readonly<Record<string, Held>>, atlas: Readonly<Record<string, Held>>): ImportStep[] {
  const steps: ImportStep[] = []
  for (const [from, to] of OVERVIEW_OPTIONS) {
    for (const level of LEVELS) {
      const value = overview[from]?.[level]
      if (value !== undefined && atlas[to]?.[level] === undefined) steps.push({ option: to, level, value })
    }
  }
  return steps
}
