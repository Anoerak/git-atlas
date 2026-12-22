import { matchRanges } from '../format/highlight.ts'
import type { CommitWithBody } from '../model/commit.ts'
import type { SearchHit, SearchMatch, SearchQuery } from '../model/search.ts'

const MAX_SNIPPET = 140

const matches = (text: string, query: SearchQuery): boolean => matchRanges(text, query).length > 0

// The first line of the body that matched, for a message search whose subject did not.
export function bodySnippet(commit: CommitWithBody, query: SearchQuery): string | null {
  if (query.mode !== 'message' || matches(commit.subject, query)) return null
  const row = commit.body.split('\n').find((line) => matches(line, query))?.trim()
  if (row === undefined) return null
  return row.length > MAX_SNIPPET ? `${row.slice(0, MAX_SNIPPET)}…` : row
}

export function toHit(commit: CommitWithBody, query: SearchQuery, found: SearchMatch[], avatar: string): SearchHit {
  return {
    hash: commit.hash,
    subject: commit.subject,
    authorName: commit.authorName,
    avatar,
    authorTime: commit.authorTime,
    snippet: bodySnippet(commit, query),
    matches: found,
  }
}
