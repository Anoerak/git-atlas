import { BODY_FORMAT, parseLogWithBody } from '../../core/git/parse-log.ts'
import type { CommitWithBody } from '../../core/model/commit.ts'
import type { GitRunner } from './git-runner.ts'

const MIN_PREFIX = 4
const MAX_CANDIDATES = 50
const HEX = /^[0-9a-f]+$/

async function reachable(git: GitRunner, hash: string): Promise<boolean> {
  const refs = await git.probe(['for-each-ref', '--count=1', `--contains=${hash}`, '--format=%(refname)', 'refs/heads', 'refs/remotes', 'refs/tags'])
  return (refs?.trim() ?? '') !== '' || (await git.probe(['merge-base', '--is-ancestor', hash, 'HEAD'])) !== null
}

// Commits whose hash starts with `prefix`, found through the object database instead of walking history.
export async function findByHashPrefix(git: GitRunner, prefix: string): Promise<CommitWithBody[]> {
  const text = prefix.trim().toLowerCase()
  if (text.length < MIN_PREFIX || !HEX.test(text)) return []
  const objects = (await git.probe(['rev-parse', `--disambiguate=${text}`]))?.split('\n').filter(Boolean).slice(0, MAX_CANDIDATES) ?? []
  if (objects.length === 0) return []
  const types = await git.run(['cat-file', '--batch-check=%(objectname) %(objecttype)'], { stdin: `${objects.join('\n')}\n` })
  const hashes = types.split('\n').filter((line) => line.endsWith(' commit')).map((line) => line.split(' ')[0]!)
  const found = hashes.length === 0 ? '' : await git.run(['log', '--no-walk=unsorted', '-z', '--no-color', `--format=${BODY_FORMAT}`, ...hashes, '--'])
  const commits = parseLogWithBody(found)
  const keep = await Promise.all(commits.map((commit) => reachable(git, commit.hash)))
  return commits.filter((_, index) => keep[index])
}
