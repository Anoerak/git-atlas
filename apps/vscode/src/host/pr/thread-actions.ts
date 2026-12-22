import * as vscode from 'vscode'
import type { GithubNotification } from '../../core/pr/model/notification.ts'
import type { NotificationStore } from './notification-store.ts'
import { canOpenInEditor, openInBrowser, openInEditor } from './open-pr.ts'
import type { PrStore } from './pr-store.ts'

const MARK_ALL = 'Mark All as Read'

// Pull requests and issues open inside VS Code when their repository is open here.
export async function openThread(prs: PrStore, notification: GithubNotification): Promise<void> {
  const { number, subjectType, repo } = notification
  const target = subjectType === 'PullRequest' ? 'pull' : subjectType === 'Issue' ? 'issue' : undefined
  if (number !== undefined && target && canOpenInEditor(prs, repo)) await openInEditor(prs, repo, number, target)
  else await openInBrowser(notification.webUrl)
}

export function findThread(store: NotificationStore, id: string): GithubNotification | undefined {
  return store.all.find((item) => item.id === id)
}

// True when the user went ahead.
export async function confirmMarkAll(): Promise<boolean> {
  const choice = await vscode.window.showWarningMessage(
    'Mark all notifications as read?',
    { modal: true, detail: 'This marks every notification on GitHub as read, including the ones that are hidden by filters. It cannot be undone from here.' },
    MARK_ALL,
  )
  return choice === MARK_ALL
}
