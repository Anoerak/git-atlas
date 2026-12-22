import type { PrAction, PrResult } from '../../core/pr/view/pr-data.ts'
import { isWebUrl } from '../../core/pr/view/web-url.ts'
import type { RepoRegistry } from '../repos/repo-registry.ts'
import { getGithubSession } from './auth.ts'
import { checkoutPullRequest } from './checkout.ts'
import { addRepo, detectRepos, removeRepo } from './manage-repos.ts'
import { openInBrowser, openPullRequest } from './open-pr.ts'
import { importOverviewSettings, showOverviewExtension } from './overview-import.ts'
import type { PullRequests } from './pull-requests.ts'
import { readHost, readPrSettings } from './settings-source.ts'
import { confirmMarkAll, findThread, openThread } from './thread-actions.ts'

const DONE_DELAY_MS = 6000
const OK: PrResult = { ok: true, message: null }
const info = (message: string): PrResult => ({ ok: true, message })
const problem = (message: string): PrResult => ({ ok: false, message })
const reason = (error: unknown): string => (error instanceof Error ? error.message : String(error))

async function signIn(pull: PullRequests, mode: 'create' | 'renew'): Promise<PrResult> {
  try {
    await getGithubSession(readHost(readPrSettings()), mode)
  } catch (error) {
    return problem(`GitHub sign-in failed: ${reason(error)}`)
  }
  await Promise.all([pull.store.refresh('auth'), pull.notifications.refresh('auth')])
  return OK
}

async function guarded(what: string, action: () => Promise<unknown>): Promise<PrResult> {
  try {
    await action()
    return OK
  } catch (error) {
    return problem(`${what} failed: ${reason(error)}`)
  }
}

export async function runPrAction(pull: PullRequests, registry: RepoRegistry, action: PrAction): Promise<PrResult> {
  const { store, notifications } = pull
  switch (action.kind) {
    case 'refresh':
      await Promise.all([store.refresh('manual'), notifications.refresh('manual')])
      return OK
    case 'signIn':
      return signIn(pull, 'create')
    case 'signInAgain':
      return signIn(pull, 'renew')
    case 'open':
      await openPullRequest(store, action.repo, action.number, action.url)
      return OK
    case 'browser':
      if (!isWebUrl(action.url)) return problem('Only web addresses can be opened.')
      await openInBrowser(action.url)
      return OK
    case 'checkout': {
      const failure = await checkoutPullRequest(store, registry, action.repo, action.branch, action.fork)
      return failure ? problem(failure) : info(`Checked out ${action.branch}.`)
    }
    case 'addRepo': {
      const message = await addRepo()
      return message ? problem(message) : OK
    }
    case 'removeRepo':
      await removeRepo(store, action.slug)
      return OK
    case 'detectRepos':
      return info(await detectRepos(store))
    case 'importOverview': {
      const count = await importOverviewSettings()
      return info(count > 0 ? `Imported ${count} options from PR Overview.` : 'There was nothing to import.')
    }
    case 'removeOverview':
      await showOverviewExtension()
      return OK
    case 'openThread': {
      const thread = findThread(notifications, action.id)
      if (thread) await openThread(store, thread)
      return OK
    }
    case 'markRead':
      return guarded('Marking the notification as read', () => notifications.markRead(action.id))
    case 'markDone':
      notifications.queueDone(action.id, DONE_DELAY_MS)
      return OK
    case 'undoDone':
      notifications.undoDone(action.id)
      return OK
    case 'mute': {
      const result = await guarded('Muting the thread', () => notifications.mute(action.id))
      return result.ok ? info('Muted. GitHub will not notify you about this thread again.') : result
    }
    case 'markAllRead':
      return (await confirmMarkAll()) ? guarded('Marking notifications as read', () => notifications.markAllRead()) : OK
  }
}

// What the window closing must not lose.
export const flushPending = (pull: PullRequests): Promise<void> => pull.notifications.flushDone()
