import { buildMatchArgs, buildSearchArgs } from '../../core/git/search-args.ts'
import { parseNameMatches, parsePatchMatches, lineTest } from '../../core/git/parse-matches.ts'
import { parseLogWithBody } from '../../core/git/parse-log.ts'
import { revisionArgs } from '../../core/git/log-args.ts'
import type { CommitWithBody } from '../../core/model/commit.ts'
import type { SearchMatch, SearchQuery, SearchResult } from '../../core/model/search.ts'
import { SEARCH_LIMIT } from '../../core/model/search.ts'
import { toHit } from '../../core/search/hits.ts'
import { avatarKey } from './avatar-key.ts'
import { GitError } from './git-runner.ts'
import type { GitRunner } from './git-runner.ts'
import { findByHashPrefix } from './search-hash.ts'

const EMPTY: SearchResult = { hits: [], scanned: 0, truncated: false, error: null }

async function countCommits(git: GitRunner, query: SearchQuery): Promise<number> {
  return Number((await git.probe(['rev-list', '--count', ...revisionArgs(query.scope), '--']))?.trim()) || 0
}

// The files and lines that made each commit match; message and author searches need no second pass.
async function readMatches(git: GitRunner, query: SearchQuery, commits: CommitWithBody[]): Promise<Map<string, SearchMatch[]>> {
  if ((query.mode !== 'content' && query.mode !== 'file') || commits.length === 0) return new Map()
  const output = (await git.probe(buildMatchArgs(query, commits.map((commit) => commit.hash)))) ?? ''
  return query.mode === 'file' ? parseNameMatches(output) : parsePatchMatches(output, lineTest(query))
}

async function findCommits(git: GitRunner, query: SearchQuery): Promise<{ commits: CommitWithBody[]; truncated: boolean }> {
  if (query.mode === 'hash') return { commits: await findByHashPrefix(git, query.text), truncated: false }
  const all = parseLogWithBody(await git.run(buildSearchArgs(query, SEARCH_LIMIT)))
  return { commits: all.slice(0, SEARCH_LIMIT), truncated: all.length > SEARCH_LIMIT }
}

export async function readSearch(git: GitRunner, query: SearchQuery): Promise<SearchResult> {
  if (query.text.trim() === '') return EMPTY
  try {
    const [{ commits, truncated }, scanned] = await Promise.all([findCommits(git, query), countCommits(git, query)])
    const found = await readMatches(git, query, commits)
    return { hits: commits.map((commit) => toHit(commit, query, found.get(commit.hash) ?? [], avatarKey(commit.authorEmail))), scanned, truncated, error: null }
  } catch (error) {
    // An invalid regular expression is the usual cause; git says so on its first line.
    if (error instanceof GitError) return { ...EMPTY, error: error.message.replace(/^fatal: /, '') }
    throw error
  }
}
