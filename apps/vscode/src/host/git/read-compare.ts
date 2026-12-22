import { LOG_FORMAT, parseLog } from '../../core/git/parse-log.ts'
import type { CommitRecord } from '../../core/model/commit.ts'
import type { CompareData, CompareMode } from '../../core/model/compare.ts'
import type { GitRunner } from './git-runner.ts'
import { readDiffFiles, totalLines } from './read-diff.ts'

const LIST_LIMIT = 200

function diffRevisions(base: string, target: string, mode: CompareMode): string[] {
  if (mode === 'working-tree') return [base]
  return mode === 'merge-base' ? [`${base}...${target}`] : [base, target]
}

async function listCommits(git: GitRunner, range: string): Promise<CommitRecord[]> {
  return parseLog(await git.run(['log', '-z', '--no-color', '--date-order', `--max-count=${LIST_LIMIT}`, `--format=${LOG_FORMAT}`, range, '--']))
}

async function countCommits(git: GitRunner, range: string): Promise<number> {
  return Number((await git.run(['rev-list', '--count', range, '--'])).trim()) || 0
}

export async function readCompare(git: GitRunner, base: string, target: string, mode: CompareMode): Promise<CompareData> {
  const [onlyInTarget, onlyInBase, targetCount, baseCount, mergeBase, files] = await Promise.all([
    listCommits(git, `${base}..${target}`),
    listCommits(git, `${target}..${base}`),
    countCommits(git, `${base}..${target}`),
    countCommits(git, `${target}..${base}`),
    git.probe(['merge-base', base, target]),
    readDiffFiles(git, diffRevisions(base, target, mode)),
  ])
  return { base, target, mode, mergeBase: mergeBase?.trim() || null, onlyInTarget, onlyInBase, targetCount, baseCount, files, ...totalLines(files) }
}
