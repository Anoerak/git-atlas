import { clearPrFilters } from './prs-facets.ts'
import { cloneTemplate, slot } from '../dom/template.ts'
import { changeSetting } from '../app/settings.ts'
import { prAction } from '../app/pr-flow.ts'
import { state } from '../state/store.ts'

interface Empty {
  title: string
  text: string
  actions: { label: string; run: () => void }[]
}

const run = (action: Parameters<typeof prAction>[0]) => () => void prAction(action)
const SIGN_IN = { label: 'Sign in to GitHub', run: run({ kind: 'signIn' }) }

// What a page says when it has nothing to list: not signed in, nowhere to look, an error, or simply nothing.
function trouble(status: string, notice: { text: string; code?: string } | null): Empty | null {
  if (status === 'loading') return { title: 'Loading', text: 'Reading from GitHub.', actions: [] }
  if (status === 'signedOut') return { title: 'Sign in to GitHub', text: 'Git Atlas reads your pull requests and notifications with your GitHub account.', actions: [SIGN_IN] }
  if (status === 'error') {
    const again = notice?.code === 'saml' ? [{ label: 'Sign in again', run: run({ kind: 'signInAgain' }) }] : []
    return { title: 'Could not read GitHub', text: notice?.text ?? 'Something went wrong while reading.', actions: [...again, { label: 'Try again', run: run({ kind: 'refresh' }) }] }
  }
  return null
}

function prsEmpty(visible: number): Empty | null {
  const { pr } = state.pr
  const problem = trouble(pr.status, pr.notice)
  if (problem) return problem
  if (pr.status === 'noRepos') {
    return { title: 'No repository yet', text: 'Open a repository with a GitHub remote, or add one by name.', actions: [{ label: 'Find open repositories', run: run({ kind: 'detectRepos' }) }, { label: 'Add a repository', run: run({ kind: 'addRepo' }) }] }
  }
  if (visible > 0) return null
  if (pr.filterSummary) return { title: 'Nothing matches the filter', text: pr.filterSummary, actions: [{ label: 'Clear filters', run: clearPrFilters }] }
  if (state.prText.trim() !== '') return { title: 'Nothing matches', text: `No pull request has "${state.prText.trim()}" in it.`, actions: [] }
  return { title: state.prScope === 'need' ? 'Nothing needs you' : 'No pull requests here', text: state.prScope === 'need' ? 'No review is waiting on you, and none of yours is failing or in conflict.' : 'Nothing is open in this group.', actions: [] }
}

function inboxEmpty(visible: number): Empty | null {
  const { inbox } = state.pr
  if (inbox.status === 'disabled') return { title: 'The inbox is off', text: 'Turn it on to read your GitHub notifications here.', actions: [{ label: 'Turn the inbox on', run: () => void changeSetting({ key: 'inboxEnabled', value: true }) }] }
  const problem = trouble(inbox.status, inbox.notice)
  if (problem) return problem
  if (visible > 0) return null
  if (inbox.filtering) return { title: 'Nothing matches the filter', text: inbox.filterSummary ?? '', actions: [{ label: 'Clear filters', run: clearPrFilters }] }
  return { title: 'You are all caught up', text: 'No notifications.', actions: [] }
}

export function emptyState(visible: number): HTMLElement | null {
  const found = state.page === 'inbox' ? inboxEmpty(visible) : prsEmpty(visible)
  if (!found) return null
  const element = cloneTemplate('t-prs-empty')
  slot(element, 'title').textContent = found.title
  slot(element, 'text').textContent = found.text
  slot(element, 'actions').append(
    ...found.actions.map((action) => {
      const button = cloneTemplate('t-prs-action')
      button.textContent = action.label
      button.addEventListener('click', action.run)
      return button
    }),
  )
  return element
}
