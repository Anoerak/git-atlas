import { relativeTime } from '../../core/format/time.ts'
import type { PullConversation } from '../../core/pr/model/pull-conversation.ts'
import type { PullDetail } from '../../core/pr/model/pull-detail.ts'
import type { PrRow } from '../../core/pr/view/pr-page.ts'
import { openRow } from '../app/pr-page-flow.ts'
import { state } from '../state/store.ts'

export type PageState = 'open' | 'draft' | 'merged' | 'closed'

// What the header of the page knows about the pull request: the list row at once, then what GitHub sent, as it arrives.
export interface PageFacts {
  repo: string
  number: number
  title: string
  url: string
  state: PageState
  author: string
  avatarUrl: string
  branch: string
  base: string
  createdAt: string
  commits: number | null
}

export const ago = (iso: string): string => (iso === '' || Number.isNaN(Date.parse(iso)) ? '' : relativeTime(Date.parse(iso) / 1000, Date.now()))

function stateOf(detail: PullDetail | null, conversation: PullConversation | null, row: PrRow | undefined): PageState {
  const source = conversation ?? detail
  if (source) return source.isDraft && source.state === 'open' ? 'draft' : source.state
  return row?.state === 'draft' ? 'draft' : 'open'
}

export function pageFacts(): PageFacts | undefined {
  const open = state.prOpen
  if (!open) return undefined
  const { data } = state.prPage
  const detail = data?.detail ?? null
  const conversation = data?.conversation ?? null
  const row = openRow()
  return {
    repo: open.repo,
    number: open.number,
    title: conversation?.title ?? detail?.title ?? row?.title ?? '',
    url: conversation?.url ?? detail?.url ?? row?.url ?? '',
    state: stateOf(detail, conversation, row),
    author: conversation?.author ?? detail?.author ?? row?.author ?? '',
    avatarUrl: conversation?.avatarUrl ?? '',
    branch: conversation?.branch ?? detail?.branch ?? row?.branch ?? '',
    base: conversation?.base ?? detail?.base ?? '',
    createdAt: conversation?.createdAt ?? detail?.createdAt ?? row?.createdAt ?? '',
    commits: conversation?.commitCount ?? null,
  }
}
