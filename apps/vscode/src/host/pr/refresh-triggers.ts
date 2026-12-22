import * as vscode from 'vscode'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { isGithubProvider } from './auth.ts'
import { debounce } from './debounce.ts'
import type { NotificationStore } from './notification-store.ts'
import type { PrStore, RefreshReason } from './pr-store.ts'
import { readPrSettings } from './settings-source.ts'

const EVENT_DEBOUNCE_MS = 500
const MINUTE_MS = 60_000
const SECTION = 'gitAtlas'
// The options that change which repositories are asked for, and which host.
const FETCH_OPTIONS = ['repos', 'excludeRepos', 'orgs', 'autoDetect', 'autoDetectAllRemotes', 'host'].map((name) => `${SECTION}.pullRequests.${name}`)
const INBOX_OPTIONS = [`${SECTION}.pullRequests.host`, `${SECTION}.pullRequests.excludeRepos`, `${SECTION}.inbox`]

function affects(event: vscode.ConfigurationChangeEvent, keys: readonly string[]): boolean {
  return event.affectsConfiguration('github-enterprise.uri') || keys.some((key) => event.affectsConfiguration(key))
}

export function registerRefreshTriggers(registry: RepoRegistry, store: PrStore, notifications: NotificationStore): vscode.Disposable {
  let timer: ReturnType<typeof setInterval> | undefined

  const refreshAll = (reason: RefreshReason): Promise<void[]> => Promise.all([store.refresh(reason), notifications.refresh(reason)])

  const restartTimer = (): void => {
    clearInterval(timer)
    const minutes = readPrSettings().refreshIntervalMinutes
    timer = minutes > 0 ? setInterval(() => void refreshAll('interval'), minutes * MINUTE_MS) : undefined
  }

  const redetect = debounce(() => void store.refresh('workspace'), EVENT_DEBOUNCE_MS)

  const subscriptions = [
    registry.onDidChangeList(redetect),
    vscode.workspace.onDidChangeWorkspaceFolders(redetect),
    vscode.authentication.onDidChangeSessions((event) => {
      if (isGithubProvider(event.provider.id)) void refreshAll('auth')
    }),
    vscode.window.onDidChangeWindowState((state) => {
      if (!state.focused) return
      // Ages and counts are worded for the moment they are read, so a return to the window redraws them.
      store.rerender()
      notifications.rerender()
      void refreshAll('focus')
    }),
    vscode.workspace.onDidChangeConfiguration((event) => {
      if (affects(event, FETCH_OPTIONS)) void store.refresh('settings')
      else if (event.affectsConfiguration(`${SECTION}.pullRequests`) || event.affectsConfiguration(`${SECTION}.alerts`)) store.rerender()
      if (affects(event, INBOX_OPTIONS)) void notifications.refresh('settings')
      if (event.affectsConfiguration(`${SECTION}.pullRequests.refreshIntervalMinutes`)) restartTimer()
    }),
  ]

  restartTimer()
  return new vscode.Disposable(() => {
    clearInterval(timer)
    subscriptions.forEach((subscription) => subscription.dispose())
  })
}
