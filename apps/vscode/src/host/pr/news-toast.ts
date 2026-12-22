import * as vscode from 'vscode'
import { describeNews } from '../../core/pr/format/news-text.ts'
import type { NewsItem } from '../../core/pr/model/news.ts'
import { openThread } from './thread-actions.ts'
import { openInBrowser, openPullRequest } from './open-pr.ts'
import { SHOW_PULL_REQUESTS } from './pr-status-bar.ts'
import type { PullRequests } from './pull-requests.ts'

const OPEN = 'Open'
const OPEN_IN_BROWSER = 'Open in Browser'
const SHOW = 'Show'
export const SHOW_INBOX = 'gitAtlas.showInbox'

async function openItem(pull: PullRequests, item: NewsItem): Promise<void> {
  if (item.notification) await openThread(pull.store, item.notification)
  else if (item.number !== undefined) await openPullRequest(pull.store, item.repo, item.number, item.url)
  else await openInBrowser(item.url)
}

// The page that has the news: the inbox when that is all there is, the pull requests otherwise.
function show(items: readonly NewsItem[]): Thenable<unknown> {
  return vscode.commands.executeCommand(items.every((item) => item.kind === 'unreadNotification') ? SHOW_INBOX : SHOW_PULL_REQUESTS)
}

// One popup for everything that is new. It disappears by itself after a few seconds and stays in the
// notification centre (the bell in the status bar) after that.
export function showNewsToast(pull: PullRequests, items: readonly NewsItem[]): void {
  const toast = describeNews(items)
  if (!toast) return
  const { single } = toast
  const buttons = single ? [OPEN, OPEN_IN_BROWSER] : [SHOW]
  const shown = toast.severity === 'warning' ? vscode.window.showWarningMessage(toast.message, ...buttons) : vscode.window.showInformationMessage(toast.message, ...buttons)
  void shown.then(async (choice) => {
    if (choice === OPEN && single) await openItem(pull, single)
    else if (choice === OPEN_IN_BROWSER && single) await openInBrowser(single.url)
    else if (choice === SHOW) await show(items)
  })
}
