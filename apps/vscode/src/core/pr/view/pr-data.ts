import type { InboxPageData } from './inbox-page.ts'
import type { PrPageData } from './pr-page.ts'

// What the Pull requests and Inbox pages draw, with the notice about the PR Overview extension.
export interface PrData {
  pr: PrPageData
  inbox: InboxPageData
  overview: OverviewNotice
}

export interface OverviewNotice {
  // The PR Overview extension is installed, so both would show the same alerts.
  installed: boolean
  // It left options that Git Atlas does not hold yet.
  importable: boolean
}

export type PrAction =
  | { kind: 'refresh' }
  | { kind: 'signIn' }
  | { kind: 'signInAgain' }
  | { kind: 'open'; repo: string; number: number; url: string }
  | { kind: 'browser'; url: string }
  | { kind: 'checkout'; repo: string; branch: string; fork: boolean }
  | { kind: 'addRepo' }
  | { kind: 'removeRepo'; slug: string }
  | { kind: 'detectRepos' }
  | { kind: 'importOverview' }
  | { kind: 'removeOverview' }
  | { kind: 'openThread'; id: string }
  | { kind: 'markRead'; id: string }
  // Hides the thread now and marks it done on GitHub after a few seconds; `undoDone` within that time puts it back.
  | { kind: 'markDone'; id: string }
  | { kind: 'undoDone'; id: string }
  // Stops GitHub notifying about the thread, and takes it out of the inbox.
  | { kind: 'mute'; id: string }
  | { kind: 'markAllRead' }

export interface PrResult {
  ok: boolean
  message: string | null
}
