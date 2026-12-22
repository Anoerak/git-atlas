import type { SearchMode, SearchResult } from '../model/search.ts'

export const SEARCH_MODE_LABELS: Record<SearchMode, string> = { message: 'Message', author: 'Author', hash: 'Hash', content: 'Content', file: 'File' }

// What each mode looks at, shown next to the filters.
export const SEARCH_NOTES: Record<SearchMode, string> = {
  message: 'Message finds commits whose subject or body contains this text.',
  author: 'Author finds commits by author name or email.',
  hash: 'Hash finds commits by the start of their hash, four characters or more.',
  content: 'Content finds commits that added or removed this text (git log -S).',
  file: 'File finds commits that touched a file whose path contains this text.',
}

const count = (value: number): string => value.toLocaleString('en-US')
const commits = (value: number): string => `${count(value)} ${value === 1 ? 'commit' : 'commits'}`

// The line under the search box: how much history was searched and how much of it is on screen.
export function describeSearch(result: SearchResult | null, loaded: number, loading: boolean): string {
  if (result === null) return loading ? 'Searching the whole history...' : ''
  if (result.error) return result.error
  if (result.hits.length === 0) return `No commits match in the whole history of ${count(result.scanned)} commits.`
  const shown = result.truncated ? `The newest ${count(result.hits.length)} matches` : commits(result.hits.length)
  return `${shown} in the whole history of all branches, not only the ${count(loaded)} loaded in the graph.`
}

export function describeSearchFoot(result: SearchResult | null): string {
  if (!result || result.error || result.hits.length === 0) return ''
  const total = `${commits(result.hits.length)}${result.truncated ? ' or more' : ''} in ${count(result.scanned)}`
  return `${total}. Click a result to load the graph down to it and select it.`
}
