import * as vscode from 'vscode'
import { attentionText } from '../../core/pr/format/attention-text.ts'
import type { Attention } from '../../core/pr/model/attention.ts'
import { summarizeAttention } from '../../core/pr/model/attention.ts'
import { summarizeCounts } from '../../core/pr/model/grouping.ts'
import type { Counts } from '../../core/pr/model/grouping.ts'
import { groupFor } from '../../core/pr/view/pr-page.ts'
import type { PullRequests } from './pull-requests.ts'
import { readPrSettings } from './settings-source.ts'

export const SHOW_PULL_REQUESTS = 'gitAtlas.showPullRequests'
export const SIGN_IN = 'gitAtlas.signIn'

// The bell is the same number as the badge on the Git Atlas icon.
function buildText(counts: Counts, needsYou: number): string {
  const failing = counts.failing > 0 ? ` $(error) ${counts.failing}` : ''
  const bell = needsYou > 0 ? ` $(bell) ${needsYou}` : ''
  return `$(git-pull-request) ${counts.mine}${failing} $(eye) ${counts.review}${bell}`
}

function buildTooltip(counts: Counts, attention: Attention, unread: number, notice: string | undefined): string {
  const lines = [
    attentionText(attention) ?? 'Nothing needs you right now',
    '',
    `My pull requests: ${counts.mine}`,
    `With failing checks: ${counts.failing}`,
    `Waiting for my review: ${counts.review}`,
    `Unread notifications: ${unread}`,
  ]
  return (notice ? [...lines, '', notice] : lines).join('\n')
}

// Next to the Git Atlas item: the counts of the pull requests, and a click opens the page.
export function createPrStatusBar(pull: PullRequests): vscode.Disposable {
  const item = vscode.window.createStatusBarItem('gitAtlas.pullRequests', vscode.StatusBarAlignment.Left, 0)
  item.name = 'Git Atlas pull requests'
  const { store, notifications } = pull

  const update = (): void => {
    const settings = readPrSettings()
    if (!settings.statusBar || store.status === 'noRepos') return item.hide()

    if (store.status === 'signedOut') {
      item.text = '$(git-pull-request) Sign in'
      item.tooltip = 'Sign in to GitHub to see your pull requests'
      item.command = SIGN_IN
      return item.show()
    }

    const sections = groupFor(store.snapshot, settings, new Date())
    item.command = SHOW_PULL_REQUESTS
    if (!sections) {
      item.text = store.status === 'error' ? '$(git-pull-request) $(warning)' : '$(git-pull-request) $(sync~spin)'
      item.tooltip = store.notice?.text ?? 'Loading pull requests'
      return item.show()
    }
    const counts = summarizeCounts(sections)
    const attention = summarizeAttention(sections, notifications.all)
    item.text = buildText(counts, attention.total)
    item.tooltip = buildTooltip(counts, attention, notifications.unreadCount, store.notice?.text)
    item.show()
  }

  update()
  return vscode.Disposable.from(pull.onDidChange(update), vscode.workspace.onDidChangeConfiguration((change) => change.affectsConfiguration('gitAtlas.pullRequests.statusBar') && update()), item)
}
