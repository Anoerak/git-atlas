import type { DateRange, SearchQuery } from '../model/search.ts'
import { revisionArgs } from './log-args.ts'
import { BODY_FORMAT } from './parse-log.ts'

const SINCE: Record<Exclude<DateRange, 'any'>, string> = { week: '1.week.ago', month: '1.month.ago', quarter: '3.months.ago', year: '12.months.ago' }
const NO_QUOTES = ['-c', 'core.quotepath=false']

const escapeRegex = (text: string): string => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
const escapeGlob = (text: string): string => text.replace(/[*?[\\]/g, '\\$&')

// The commit-level condition of a message, author or content search.
export function matchArgs(query: SearchQuery): string[] {
  const { text, mode, regex, matchCase } = query
  if (mode === 'message') return [`--grep=${text}`]
  if (mode === 'author') return [`--author=${text}`]
  if (mode === 'content') return !regex && matchCase ? [`-S${text}`] : [`-G${regex ? text : escapeRegex(text)}`]
  return []
}

export function pathspecs(query: SearchQuery): string[] {
  if (query.mode === 'file') return [`${query.matchCase ? ':(glob)' : ':(icase)'}*${escapeGlob(query.text)}*`]
  return query.path ? [query.path] : []
}

// Case and regex flags apply to the query and to the author filter alike.
function patternFlags(query: SearchQuery): string[] {
  return [query.regex ? '--extended-regexp' : '--fixed-strings', ...(query.matchCase ? [] : ['--regexp-ignore-case'])]
}

// Asks for one commit more than `limit` so the caller can tell whether there are more matches.
export function buildSearchArgs(query: SearchQuery, limit: number): string[] {
  const filters = [
    ...(query.author && query.mode !== 'author' ? [`--author=${query.author}`] : []),
    ...(query.range === 'any' ? [] : [`--since=${SINCE[query.range]}`]),
  ]
  return [
    ...NO_QUOTES, 'log', '-z', '--no-color', '--date-order', `--max-count=${limit + 1}`, `--format=${BODY_FORMAT}`,
    ...matchArgs(query), ...patternFlags(query), ...filters, ...revisionArgs(query.scope), '--', ...pathspecs(query),
  ]
}

// Second pass over the hits: the matching lines of a content search or the matching files of a file search.
export function buildMatchArgs(query: SearchQuery, hashes: string[]): string[] {
  const walk = ['log', '--no-walk=unsorted', '--no-color', '--no-ext-diff', '--format=%x01%H']
  if (query.mode === 'file') return [...NO_QUOTES, ...walk, '--name-only', ...hashes, '--', ...pathspecs(query)]
  return [...NO_QUOTES, ...walk, '-p', '-U0', ...matchArgs(query), ...(query.matchCase ? [] : ['--regexp-ignore-case']), ...hashes, '--']
}
