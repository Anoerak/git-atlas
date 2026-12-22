import type { SearchQuery } from '../model/search.ts'

export type Range = [start: number, end: number]

// Where the query matches inside `text`, for drawing marks. Hash and file searches match the text as typed.
export function matchRanges(text: string, query: Pick<SearchQuery, 'text' | 'regex' | 'matchCase' | 'mode'>): Range[] {
  if (query.text === '') return []
  const regex = query.regex && query.mode !== 'hash' && query.mode !== 'file'
  let pattern: RegExp
  try {
    pattern = new RegExp(regex ? query.text : query.text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), query.matchCase ? 'g' : 'gi')
  } catch {
    return []
  }
  const ranges: Range[] = []
  for (const match of text.matchAll(pattern)) {
    if (match[0] === '') continue
    ranges.push([match.index, match.index + match[0].length])
  }
  return ranges
}
