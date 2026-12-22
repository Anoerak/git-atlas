import { parseNumstat, withStats } from '../../core/git/parse-diff.ts'
import { parseStatus } from '../../core/git/parse-status.ts'
import type { ParsedStatus } from '../../core/git/parse-status.ts'
import type { StatusData } from '../../core/model/status.ts'
import type { GitRunner } from './git-runner.ts'
import { readFetchedAt } from './read-fetch-time.ts'
import { readOperation } from './read-operation.ts'
import { readRebaseProgress } from './read-rebase-progress.ts'

const STATUS_ARGS = ['status', '--porcelain=v2', '-z', '--branch', '--untracked-files=all']

export async function readParsedStatus(git: GitRunner): Promise<ParsedStatus> {
  return parseStatus(await git.run(STATUS_ARGS))
}

export async function readStatus(git: GitRunner): Promise<StatusData> {
  const [parsed, unstagedStats, stagedStats, operation, fetchedAt] = await Promise.all([
    readParsedStatus(git),
    git.run(['diff', '--numstat', '-z', '--no-ext-diff']),
    git.run(['diff', '--cached', '--numstat', '-z', '--no-ext-diff']),
    readOperation(git),
    readFetchedAt(git),
  ])
  return {
    branch: parsed.branch,
    upstream: parsed.upstream,
    ahead: parsed.ahead,
    behind: parsed.behind,
    headHash: parsed.headHash,
    operation,
    rebase: operation === 'rebase' ? await readRebaseProgress(git, parsed.conflicted.length) : null,
    fetchedAt,
    staged: withStats(parsed.staged, parseNumstat(stagedStats)),
    changed: withStats(parsed.changed, parseNumstat(unstagedStats)),
    untracked: parsed.untracked,
    conflicted: parsed.conflicted,
  }
}
