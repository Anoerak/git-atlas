import type { FilePatch } from '../github/fetch-pull-detail.ts'
import type { PullConversation } from '../model/pull-conversation.ts'
import type { PullDetail } from '../model/pull-detail.ts'

// What one pull request needs beyond the list: each part is read apart, so one that fails leaves the other.
export interface PullPageData {
  detail: PullDetail | null
  conversation: PullConversation | null
  // Why a part is missing, in words the page can show.
  detailError: string | null
  conversationError: string | null
}

export interface PullPatchData {
  files: FilePatch[]
  error: string | null
}

// 'detail' is what the side panel shows; 'both' is the whole page.
export type PullParts = 'detail' | 'both'
