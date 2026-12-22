import { REFS_FORMAT, parseRefs } from '../../core/git/parse-refs.ts'
import { STASH_FORMAT, parseStashes } from '../../core/git/parse-stash.ts'
import type { RefsData } from '../../core/model/ref.ts'
import type { GitRunner } from './git-runner.ts'

export async function readRefs(git: GitRunner): Promise<RefsData> {
  const [refsText, remotesText, stashText, headName, headHash, mergedText] = await Promise.all([
    git.run(['for-each-ref', `--format=${REFS_FORMAT}`, 'refs/heads', 'refs/remotes', 'refs/tags']),
    git.probe(['remote']),
    git.probe(['stash', 'list', `--format=${STASH_FORMAT}`]),
    git.probe(['symbolic-ref', '--short', '-q', 'HEAD']),
    git.probe(['rev-parse', '--verify', '-q', 'HEAD']),
    git.probe(['for-each-ref', '--merged=HEAD', '--format=%(refname)', 'refs/heads']),
  ])
  const remoteNames = (remotesText ?? '').split('\n').map((name) => name.trim()).filter(Boolean)
  const merged = new Set((mergedText ?? '').split('\n').filter(Boolean))
  const all = parseRefs(refsText, remoteNames).map((ref) => (ref.kind === 'branch' && !ref.current && merged.has(ref.fullName) ? { ...ref, merged: true } : ref))
  return {
    branches: all.filter((ref) => ref.kind === 'branch'),
    remotes: all.filter((ref) => ref.kind === 'remote'),
    remoteNames,
    tags: all.filter((ref) => ref.kind === 'tag'),
    stashes: parseStashes(stashText ?? ''),
    head: { name: headName?.trim() || null, hash: headHash?.trim() || null },
  }
}
