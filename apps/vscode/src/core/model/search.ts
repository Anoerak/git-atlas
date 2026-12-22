import type { GraphFilter } from './graph.ts'

export type SearchMode = 'message' | 'author' | 'hash' | 'content' | 'file'
export type DateRange = 'any' | 'week' | 'month' | 'quarter' | 'year'

export const SEARCH_MODES: SearchMode[] = ['message', 'author', 'hash', 'content', 'file']
export const SEARCH_LIMIT = 200

export interface SearchQuery {
  text: string
  mode: SearchMode
  matchCase: boolean
  regex: boolean
  // Narrows every mode except author.
  author: string | null
  range: DateRange
  path: string | null
  scope: GraphFilter
}

// A file that made a content or file search match, with the first matching line for content.
export interface SearchMatch {
  path: string
  line: string | null
}

export interface SearchHit {
  hash: string
  subject: string
  authorName: string
  avatar: string
  authorTime: number
  // The part of the message body that matched, when the subject did not.
  snippet: string | null
  matches: SearchMatch[]
}

export interface SearchResult {
  hits: SearchHit[]
  // Commits in the searched history.
  scanned: number
  truncated: boolean
  error: string | null
}
